// SPDX-License-Identifier: GPL-3.0-or-later
//! `LOCALE_IO` from `common/locale_io.cpp`: switch the numeric locale to "C" while at
//! least one instance exists, restoring the user's locale when the last one goes.
//!
//! The source keeps its state in file-static globals (`locale_mutex`, `locale_count`,
//! `locale_wxLocale`, `locale_user_locale`). A portable crate has no global state, so
//! the host owns one [`LocaleIoGlobals`] per process and passes it by exclusive
//! reference: that exclusive borrow is the serialisation `std::lock_guard` gives over
//! `locale_mutex`, which has no other observable effect.
//!
//! The source has two configurations ([`LocaleIoConfig`]), chosen by `USE_WXLOCALE`
//! (1 exactly when `_WIN32` is defined). The C library's `setlocale` and wxWidgets'
//! `wxLocale` are the host's ([`LocaleIoHost`]): the port makes their calls, with the
//! source's arguments and in its order, and what they do to the process is the host's
//! reply. The `_WIN32 && DEBUG` assert filter (`KiAssertFilter`, `wxSetAssertHandler`,
//! `wxSetDefaultAssertHandler`) sits inside `#if !USE_WXLOCALE`, which is false whenever
//! `_WIN32` is defined, so it is compiled in no configuration and has nothing to port.

use alloc::ffi::CString;
use core::ffi::CStr;

/// The preprocessor configuration of `locale_io.cpp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleIoConfig {
    /// `USE_WXLOCALE` 0 (`_WIN32` not defined, the Linux reference included):
    /// `setlocale( LC_NUMERIC, ... )`.
    SetLocale,
    /// `USE_WXLOCALE` 1 (`_WIN32` defined): `new wxLocale( "C", "C", "C", false )`.
    WxLocale,
}

/// The `setlocale` category argument. The source only passes `LC_NUMERIC`, whose value
/// is the C library's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleCategory {
    /// `LC_NUMERIC`.
    Numeric,
}

/// The C library and wxWidgets calls `LOCALE_IO` makes.
pub trait LocaleIoHost {
    /// The host's `wxLocale*` (never null): a non-owning handle. `Copy` rules out a `Drop`
    /// implementation, so overwriting or dropping a handle never destroys the locale, as
    /// overwriting or discarding the raw pointer does not; only
    /// [`delete_wx_locale`](Self::delete_wx_locale) destroys it.
    type WxLocale: Copy;

    /// `char* setlocale( int aCategory, const char* aLocale )`. `locale` `None` is a null
    /// pointer (a query); a `None` reply is a null result.
    fn setlocale(&mut self, category: LocaleCategory, locale: Option<&CStr>) -> Option<CString>;

    /// `new wxLocale( aName, aShortName, aLocale, aLoadDefault )`, including the implicit
    /// `wxString( const char* )` conversions of its three narrow arguments.
    fn new_wx_locale(
        &mut self,
        name: &CStr,
        short_name: &CStr,
        locale: &CStr,
        load_default: bool,
    ) -> Self::WxLocale;

    /// `delete aLocale` of a non-null pointer: `wxLocale::~wxLocale` and the release.
    fn delete_wx_locale(&mut self, locale: Self::WxLocale);
}

/// An operation whose reference evaluation is undefined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleIoError {
    /// `setlocale( LC_NUMERIC, nullptr )` returned null, and the constructor assigns
    /// that pointer to a `std::string` (`basic_string( const char* )` requires a valid
    /// C string). The count has already been incremented, as in the source.
    NullLocaleName,
}

/// The file-static state of `locale_io.cpp`. `L` is the host's non-owning `wxLocale*`
/// handle; it is `Copy`, so dropping the state never destroys a locale (the C++ statics are
/// never deleted either). An owning handle with a destructor is rejected at compile time:
///
/// ```compile_fail
/// struct Owning;
/// impl Drop for Owning {
///     fn drop(&mut self) {}
/// }
/// fn take(_state: kicad_common::locale_io::LocaleIoGlobals<Owning>) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleIoGlobals<L: Copy> {
    /// The configuration the state belongs to.
    pub config: LocaleIoConfig,
    /// `static unsigned int locale_count`: the nesting count, wrapping modulo 2^32 as the
    /// unsigned increment and decrement do.
    pub count: u32,
    /// `static std::string locale_user_locale`: the locale restored by the last
    /// destructor. It is only ever assigned from a C string, so it holds no NUL. It is
    /// declared, and unused, in the wxLocale configuration too.
    pub user_locale: CString,
    /// `static wxLocale* locale_wxLocale` (wxLocale configuration only); `None` is null.
    pub wx_locale: Option<L>,
}

impl<L: Copy> LocaleIoGlobals<L> {
    /// The statics' initial values: count 0, an empty user locale, a null `wxLocale*`.
    #[must_use]
    pub fn new(config: LocaleIoConfig) -> Self {
        Self {
            config,
            count: 0,
            user_locale: CString::default(),
            wx_locale: None,
        }
    }

    /// `LOCALE_IO::LOCALE_IO()`.
    ///
    /// `if( locale_count++ == 0 )`: the count is incremented first (wrapping), and only
    /// the instance that found it 0 switches the locale. The wxLocale configuration
    /// stores `new wxLocale( C_LANG, C_LANG, C_LANG, false )` with `C_LANG` `"C"`,
    /// replacing (and so leaking, without a host call) any previous pointer. The setlocale
    /// configuration stores the reply of `setlocale( LC_NUMERIC, nullptr )`, then calls
    /// `setlocale( LC_NUMERIC, "C" )` and ignores its result.
    pub fn construct<H>(&mut self, host: &mut H) -> Result<(), LocaleIoError>
    where
        H: LocaleIoHost<WxLocale = L> + ?Sized,
    {
        let previous = self.count;
        self.count = previous.wrapping_add(1);

        if previous == 0 {
            match self.config {
                LocaleIoConfig::WxLocale => {
                    let created = host.new_wx_locale(c"C", c"C", c"C", false);
                    // The assignment overwrites the pointer; a previous object is leaked.
                    let _leaked = self.wx_locale.replace(created);
                }
                LocaleIoConfig::SetLocale => {
                    // Store the user locale name, to restore this locale later, in dtor.
                    self.user_locale = host
                        .setlocale(LocaleCategory::Numeric, None)
                        .ok_or(LocaleIoError::NullLocaleName)?;
                    // Switch the locale to C locale, to read/write files with fp numbers.
                    let _ignored = host.setlocale(LocaleCategory::Numeric, Some(c"C"));
                }
            }
        }

        Ok(())
    }

    /// `LOCALE_IO::~LOCALE_IO()`.
    ///
    /// `if( --locale_count == 0 )`: the count is decremented first (wrapping, so a
    /// destructor at count 0 leaves `UINT_MAX` and does nothing else), and the instance
    /// that brings it to 0 reverts to the user locale. The wxLocale configuration deletes
    /// the stored `wxLocale` (`delete` of a null pointer makes no call) and nulls it; the
    /// setlocale configuration calls `setlocale( LC_NUMERIC, locale_user_locale.c_str() )`
    /// and ignores its result.
    pub fn destruct<H>(&mut self, host: &mut H)
    where
        H: LocaleIoHost<WxLocale = L> + ?Sized,
    {
        self.count = self.count.wrapping_sub(1);

        if self.count == 0 {
            // revert to the user locale
            match self.config {
                LocaleIoConfig::WxLocale => {
                    // Deleting the wxLocale restored the previous locale.
                    if let Some(locale) = self.wx_locale.take() {
                        host.delete_wx_locale(locale);
                    }
                }
                LocaleIoConfig::SetLocale => {
                    let _ignored =
                        host.setlocale(LocaleCategory::Numeric, Some(self.user_locale.as_c_str()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;
    use alloc::vec::Vec;

    #[derive(Debug, PartialEq, Eq)]
    enum Call {
        Set(Option<CString>),
        New(u32),
        Delete(u32),
    }

    #[derive(Default)]
    struct Host {
        replies: Vec<Option<CString>>,
        calls: Vec<Call>,
        next: u32,
    }

    impl LocaleIoHost for Host {
        type WxLocale = u32;

        fn setlocale(&mut self, _: LocaleCategory, locale: Option<&CStr>) -> Option<CString> {
            self.calls.push(Call::Set(locale.map(CStr::to_owned)));
            if self.replies.is_empty() {
                None
            } else {
                self.replies.remove(0)
            }
        }

        fn new_wx_locale(&mut self, name: &CStr, short: &CStr, locale: &CStr, load: bool) -> u32 {
            assert!(name == c"C" && short == c"C" && locale == c"C" && !load);
            self.next += 1;
            self.calls.push(Call::New(self.next));
            self.next
        }

        fn delete_wx_locale(&mut self, locale: u32) {
            self.calls.push(Call::Delete(locale));
        }
    }

    #[test]
    fn nesting_switches_once() -> Result<(), LocaleIoError> {
        let mut host = Host {
            replies: Vec::from([
                Some(CString::from(c"de_DE.UTF-8")),
                Some(CString::from(c"C")),
            ]),
            ..Host::default()
        };
        let mut globals = LocaleIoGlobals::<u32>::new(LocaleIoConfig::SetLocale);
        globals.construct(&mut host)?;
        globals.construct(&mut host)?;
        globals.destruct(&mut host);
        globals.destruct(&mut host);
        assert_eq!(
            host.calls,
            [
                Call::Set(None),
                Call::Set(Some(CString::from(c"C"))),
                Call::Set(Some(CString::from(c"de_DE.UTF-8"))),
            ]
        );
        assert_eq!(globals.count, 0);
        Ok(())
    }

    #[test]
    fn destructor_first_wraps() -> Result<(), LocaleIoError> {
        let mut host = Host::default();
        let mut globals = LocaleIoGlobals::<u32>::new(LocaleIoConfig::WxLocale);
        globals.destruct(&mut host);
        assert_eq!(globals.count, u32::MAX);
        globals.construct(&mut host)?;
        assert_eq!(globals.count, 0);
        assert!(host.calls.is_empty());
        globals.construct(&mut host)?;
        globals.destruct(&mut host);
        assert_eq!(host.calls, [Call::New(1), Call::Delete(1)]);
        Ok(())
    }

    #[test]
    fn null_query_is_undefined() {
        let mut host = Host::default();
        let mut globals = LocaleIoGlobals::<u32>::new(LocaleIoConfig::SetLocale);
        assert_eq!(
            globals.construct(&mut host),
            Err(LocaleIoError::NullLocaleName)
        );
        assert_eq!(globals.count, 1);
    }
}

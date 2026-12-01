// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use alloc::vec;
use kicad_wx_stl_compat::ostream::{IoState, StreamBuf};

type Seen = Vec<WxAssert>;

fn returning(seen: &mut Seen) -> impl FnMut(&WxAssert) -> UiResult<()> + '_ {
    |at: &WxAssert| {
        seen.push(*at);
        Ok(())
    }
}

fn wx(units: &[WChar]) -> WxString {
    WxString::from_units(units).unwrap_or_default()
}

fn bytes_of(u: &UiResult<Utf8>) -> Option<&[u8]> {
    u.as_ref().ok().map(Utf8::as_string)
}

#[test]
fn wx_string_constructor_encodes_strictly() {
    let mut seen = Seen::new();
    let made = Utf8::from_wx_string(
        &wx(&[0x41, 0xE9, 0xD800, 0x10_FFFF]),
        &mut returning(&mut seen),
    );
    assert_eq!(
        bytes_of(&made),
        Some(&b"A\xc3\xa9\xed\xa0\x80\xf4\x8f\xbf\xbf"[..])
    );
    // A NUL unit ends the C string; a later invalid code still fails the whole conversion.
    let made = Utf8::from_wx_string(&wx(&[0x41, 0, 0x42]), &mut returning(&mut seen));
    assert_eq!(bytes_of(&made), Some(&b"A"[..]));
    let made = Utf8::from_wx_string(&wx(&[0x41, 0, 0x11_0000]), &mut returning(&mut seen));
    assert_eq!(bytes_of(&made), Some(&b""[..]));
    assert_eq!(seen, vec![STRICT_UTF8_ASSERT]);
    // The production handler defers.
    assert_eq!(
        Utf8::from_wx_string(&wx(&[0x11_0000]), &mut deferred_assert).err(),
        Some(UiHeaderError::Unported {
            upstream: WX_ON_ASSERT,
            unit: UNIT
        })
    );
}

#[test]
fn wchar_constructor_keeps_the_prefix_before_a_failure() {
    let mut seen = Seen::new();
    let made = Utf8::from_wchar(&[0x41, 0x42, 0x11_0000, 0x43], &mut returning(&mut seen));
    assert_eq!(bytes_of(&made), Some(&b"AB"[..]));
    assert_eq!(seen, vec![STRICT_UTF8_ASSERT]);
    // wcslen stops at a NUL unit before the invalid code: no assertion.
    let mut seen = Seen::new();
    let made = Utf8::from_wchar(&[0x41, 0, 0x11_0000], &mut returning(&mut seen));
    assert_eq!(bytes_of(&made), Some(&b"A"[..]));
    assert!(seen.is_empty());
    // A unit 0x80000000 encodes a NUL byte, which ends the C string.
    let made = Utf8::from_wchar(&[0x41, i32::MIN, 0x42], &mut deferred_assert);
    assert_eq!(bytes_of(&made), Some(&b"A"[..]));
    // Masked to 31 bits.
    let made = Utf8::from_wchar(&[-0x7FFF_FFBF], &mut deferred_assert);
    assert_eq!(bytes_of(&made), Some(&b"A"[..]));
    let made = Utf8::from_wchar(&[], &mut deferred_assert);
    assert_eq!(bytes_of(&made), Some(&b""[..]));
}

/// `catch( ... )`: an allocation failure anywhere in the `try` block, injected here, continues
/// with `wxSafeConvertWX2MB( txt )` (production: the typed deferral) and assigns its result.
#[test]
fn wchar_constructor_recovers_after_a_failed_try_block() {
    let failing =
        |_: &[WChar], _: &mut OnAssert<'_>| -> UiResult<Utf8> { Err(alloc_error(FROM_WCHAR)) };
    let deferral = UiHeaderError::Unported {
        upstream: WX_SAFE_CONVERT_WX2MB,
        unit: UNIT,
    };
    // The production recovery defers, with the units before the first NUL unit.
    assert_eq!(deferred_safe_convert(&[0x41]), Err(deferral));
    let made = from_wchar_with(
        &[0x41],
        &mut deferred_assert,
        failing,
        deferred_safe_convert,
    );
    assert_eq!(made, Err(deferral));
    // A recovery that succeeds is assigned.
    let mut given = Vec::new();
    let made = from_wchar_with(&[0x41, 0x42], &mut deferred_assert, failing, |txt| {
        given = txt.to_vec();
        Ok(b"AB".to_vec())
    });
    assert_eq!(bytes_of(&made), Some(&b"AB"[..]));
    assert_eq!(given, vec![0x41, 0x42]);
    // The recovered wxCharBuffer is assigned as a C string, so it ends at its first NUL: for
    // { 'A', INT_MIN, 'B' } the strict fallback writes 41 00 42 and m_s becomes "A".
    let made = from_wchar_with(
        &[0x41, i32::MIN, 0x42],
        &mut deferred_assert,
        failing,
        |_| Ok(b"A\0B".to_vec()),
    );
    assert_eq!(bytes_of(&made), Some(&b"A"[..]));
    // A recovery that fails propagates its error (outside the catch, as in the reference).
    let made = from_wchar_with(&[0x41], &mut deferred_assert, failing, |_| {
        Err(alloc_error(WX_SAFE_CONVERT_WX2MB))
    });
    assert_eq!(made, Err(alloc_error(WX_SAFE_CONVERT_WX2MB)));
    // An assertion handler's error is not an exception: no recovery.
    let made = from_wchar_with(
        &[0x11_0000],
        &mut deferred_assert,
        convert_wchar,
        |_| -> UiResult<Vec<u8>> { Ok(b"unused".to_vec()) },
    );
    assert_eq!(
        made,
        Err(UiHeaderError::Unported {
            upstream: WX_ON_ASSERT,
            unit: UNIT
        })
    );
    // An assertion handler stop is never caught, even when the handler's error is an Alloc.
    let marker = UiHeaderError::Alloc {
        upstream: "assertion host marker",
    };
    let mut stop = |_: &WxAssert| -> UiResult<()> { Err(marker) };
    let made = from_wchar_with(&[0x11_0000], &mut stop, convert_wchar, |_| {
        Ok(b"unused".to_vec())
    });
    assert_eq!(made, Err(marker));
    let made = Utf8::from_wchar(&[0x11_0000], &mut stop);
    assert_eq!(made, Err(marker));
    // A successful try block never reaches the recovery.
    let made = from_wchar_with(
        &[0x41, 0xE9],
        &mut deferred_assert,
        convert_wchar,
        |_| -> UiResult<Vec<u8>> { Ok(b"unused".to_vec()) },
    );
    assert_eq!(bytes_of(&made), Some(&b"A\xc3\xa9"[..]));
}

#[test]
fn append_unicode_follows_the_wchar_conversion() {
    let mut seen = Seen::new();
    let mut s = Utf8::from_string(b"x").unwrap_or_default();
    let mut handler = returning(&mut seen);
    for w in [
        0x41,
        0x7F,
        0x80,
        0xFFFF,
        0x1_F600,
        0x8000_0041,
        0x8000_0000,
        0x11_0000,
    ] {
        assert!(s.append_unicode(w, &mut handler).is_ok());
    }
    drop(handler);
    assert_eq!(
        s.as_string(),
        b"xA\x7f\xc2\x80\xef\xbf\xbf\xf0\x9f\x98\x80A"
    );
    assert_eq!(seen, vec![STRICT_UTF8_ASSERT]);
    // A deferred assertion leaves the string unchanged.
    assert!(s.append_unicode(0xFFFF_FFFF, &mut deferred_assert).is_err());
    assert_eq!(s.as_string().len(), 13);
}

#[test]
fn assign_wx_string_replaces_the_bytes() {
    let mut s = Utf8::from_string(b"old").unwrap_or_default();
    assert!(s
        .assign_wx_string(&wx(&[0x62, 0x3A9]), &mut deferred_assert)
        .is_ok());
    assert_eq!(s.as_string(), b"b\xce\xa9");
    let mut seen = Seen::new();
    assert!(s
        .assign_wx_string(&wx(&[0x7FFF_FFFF]), &mut returning(&mut seen))
        .is_ok());
    assert_eq!(s.as_string(), b"");
}

#[test]
fn wx_str_decodes_strictly_and_cuts_at_nul() {
    let decode = |bytes: &[u8]| {
        Utf8::from_string(bytes)
            .and_then(|s| s.wx_str())
            .map(|w| w.units().to_vec())
            .unwrap_or_default()
    };
    assert_eq!(decode(b"A\xc3\xa9"), vec![0x41, 0xE9]);
    assert_eq!(decode(b"\xed\xa0\x80"), vec![0xD800]);
    assert_eq!(decode(b"\xf4\xbf\xbf\xbf"), vec![0x13_FFFF]);
    assert_eq!(decode(b"\xc0\x80"), Vec::<WChar>::new());
    assert_eq!(decode(b"A\xc3"), Vec::<WChar>::new());
    // An embedded NUL byte ends c_str(); an overlong NUL unit ends the std::wstring.
    assert_eq!(decode(b"A\0B"), vec![0x41]);
    assert_eq!(decode(b"A\xe0\x80\x80B"), vec![0x41]);
    let s = Utf8::from_string(b"z").unwrap_or_default();
    assert_eq!(s.to_wx_string(), s.wx_str());
}

#[test]
fn stream_insertion_writes_every_byte() {
    let s = Utf8::from_string(b"a\0b").unwrap_or_default();
    let Ok(buffer) = StreamBuf::new(None, false) else {
        return;
    };
    let mut out = OStream::new(buffer);
    out.width = 5;
    out.fill = b'.';
    out.flags.left = true;
    assert!(insert(&mut out, &s, CallContext::NORMAL).is_ok());
    assert_eq!(out.host().bytes(), b"a\0b..");
    assert_eq!(out.width, 0);
    // A failed stream writes nothing; badbit with failbit in the mask throws.
    let Ok(buffer) = StreamBuf::new(None, false) else {
        return;
    };
    let mut bad = OStream::new(buffer);
    assert!(bad.clear(IoState::BAD).is_ok());
    assert!(bad.set_exceptions(IoState::FAIL).is_ok());
    assert_eq!(
        insert(&mut bad, &s, CallContext::NORMAL).err(),
        Some(InsertError::Failure)
    );
    assert!(bad.host().bytes().is_empty());
}

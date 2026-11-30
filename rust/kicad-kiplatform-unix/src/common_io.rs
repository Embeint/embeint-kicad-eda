// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/kiplatform/os/common/io.cpp` (unit [`OS_COMMON_UI`]), the Linux (`!_WIN32`)
//! configuration the reference compiles: the atomic-save helpers, `MAPPED_FILE::readIntoBuffer`
//! and the `FILE_LOCK` members.
//!
//! Every C library and wxWidgets file call is a [`UnixHost`] method made with the reference
//! arguments in the reference order; the calls into `os/unix/io.cpp` (`DuplicatePermissions`,
//! `CaptureTargetAttributes`, `ApplyTargetAttributes`, `FlushToDisk`) are the accepted bodies in
//! [`crate::io`]. `MakeSiblingTempPath`'s `static std::atomic<unsigned> s_counter` is the
//! platform state [`CommonIo`].

use alloc::vec::Vec;

use kicad_kiplatform::io::{FileLock, FileLockState, RuntimeError};
use kicad_kiplatform::owners::OS_COMMON_UI;
use kicad_map_helpers::{WChar, WxString};

use crate::host::{Conv, Trace, UnixHost, Warning, ATOMIC_SAVE_TRACE};
use crate::io::{self as unix_io, runtime_error, PATH_MAX};
use crate::wx::{as_char_buf, concat, from_utf8, lit, mid, units};
use crate::{c_str, reserve, Ptr, Result, UnixError};

/// The unit these bodies belong to.
pub const UNIT: &str = OS_COMMON_UI;

/// `O_RDONLY`.
pub const O_RDONLY: i32 = 0;
/// `O_WRONLY`.
pub const O_WRONLY: i32 = 0o1;
/// `O_RDWR`.
pub const O_RDWR: i32 = 0o2;
/// `O_CREAT`.
pub const O_CREAT: i32 = 0o100;
/// `O_EXCL`.
pub const O_EXCL: i32 = 0o200;
/// `O_DIRECTORY` (defined on Linux, so `FlushDirectory` includes it).
pub const O_DIRECTORY: i32 = 0o200_000;
/// `O_CLOEXEC`.
pub const O_CLOEXEC: i32 = 0o2_000_000;
/// `LOCK_EX`.
pub const LOCK_EX: i32 = 2;
/// `LOCK_NB`.
pub const LOCK_NB: i32 = 4;
/// `LOCK_UN`.
pub const LOCK_UN: i32 = 8;
/// `SEEK_SET`.
pub const SEEK_SET: i32 = 0;
/// `SEEK_END`.
pub const SEEK_END: i32 = 2;
/// `EEXIST`.
pub const EEXIST: i32 = 17;
/// `EINVAL`.
pub const EINVAL: i32 = 22;
/// `EWOULDBLOCK` (`EAGAIN`).
pub const EWOULDBLOCK: i32 = 11;
/// `ENOTSUP` (`EOPNOTSUPP` on Linux).
pub const ENOTSUP: i32 = 95;
/// `OpenUniqueSiblingTempFile`'s mode for an existing target (`0600`) and a new one (`0666`).
pub const PRIVATE_MODE: u32 = 0o600;
/// The mode of a new target, and of `FILE_LOCK::Acquire`'s exclusive create.
pub const DEFAULT_MODE: u32 = 0o666;
/// The `for( unsigned attempt = 0; attempt < 32; ++attempt )` retry budget.
pub const RETRY_BUDGET: u32 = 32;
/// `char buffer[4096]` of `FILE_LOCK::ReadAll`.
pub const READ_CHUNK: u64 = 4096;

const S_IFMT: u32 = 0o170_000;
const S_IFLNK: u32 = 0o120_000;

/// `os/common/io.cpp`'s translation-unit state: `MakeSiblingTempPath`'s
/// `static std::atomic<unsigned> s_counter{ 0 }`, which a process starts at zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommonIo {
    /// `s_counter`.
    pub counter: u32,
}

/// The units of `text` a `%s` conversion of a `wxString` argument prints: `wxString::Format`
/// passes `wc_str()` to `vswprintf` for `%ls`, which stops at the first NUL unit.
fn printed(text: &[WChar]) -> &[WChar] {
    match text.iter().position(|&u| u == 0) {
        Some(end) => text.get(..end).unwrap_or(text),
        None => text,
    }
}

/// `wxString::Format( wxT( format ), args... )` of a format whose only conversions are `%s`
/// with `wxString` arguments, in order.
fn format_s(format: &str, args: &[&[WChar]]) -> Result<WxString> {
    let mut out: Vec<WChar> = Vec::new();
    let pieces: Vec<&str> = format.split("%s").collect();
    if pieces.len() != args.len() + 1 {
        return Err(UnixError::Undefined("format and argument count differ"));
    }
    for (index, piece) in pieces.iter().enumerate() {
        reserve(&mut out, piece.len())?;
        out.extend(piece.bytes().map(WChar::from));
        if let Some(arg) = args.get(index) {
            let arg = printed(arg);
            reserve(&mut out, arg.len())?;
            out.extend_from_slice(arg);
        }
    }
    units(&out)
}

/// `%u` of an `unsigned`: its decimal digits.
fn decimal(mut value: u32) -> Vec<WChar> {
    let mut digits = Vec::new();
    loop {
        digits.push(WChar::from(b'0' + (value % 10) as u8));
        value /= 10;
        if value == 0 {
            break;
        }
    }
    digits.reverse();
    digits
}

/// `wxString::FromUTF8( strerror( errnum ) )`.
fn strerror_text<H: UnixHost + ?Sized>(host: &mut H, errnum: i32) -> Result<WxString> {
    let message = host.strerror(errnum)?;
    from_utf8(Some(&message))
}

/// `wxString MakeSiblingTempPath( const wxString& aTargetPath )`:
/// `aTargetPath + wxString::Format( wxT( ".kicad-save-%u-%u" ), pid, counter )`, where
/// `counter` is `s_counter.fetch_add( 1 )` (modulo 2^32) and `pid` is
/// `static_cast<unsigned>( getpid() )`.
pub fn make_sibling_temp_path<H: UnixHost + ?Sized>(
    host: &mut H,
    state: &mut CommonIo,
    target_path: &WxString,
) -> Result<WxString> {
    let counter = state.counter;
    state.counter = counter.wrapping_add(1);
    let pid = u32::from_ne_bytes(host.getpid()?.to_ne_bytes());
    let pid = decimal(pid);
    let counter = decimal(counter);
    concat(&[
        target_path.units(),
        lit(".kicad-save-")?.units(),
        &pid,
        &[WChar::from(b'-')],
        &counter,
    ])
}

/// `FILE* OpenUniqueSiblingTempFile( const wxString& aTargetPath, const wxString& aMode,
/// wxString* aTempPathOut, wxString* aError )`: exclusively create a sibling temporary file
/// (private when the target exists), retrying a taken name up to 32 times, and open a stream
/// on it.
pub fn open_unique_sibling_temp_file<H: UnixHost + ?Sized>(
    host: &mut H,
    state: &mut CommonIo,
    target_path: &WxString,
    mode: &WxString,
    temp_path_out: Option<&mut WxString>,
    error: Option<&mut WxString>,
) -> Result<Option<Ptr>> {
    let create_mode = if host.wx_file_exists(target_path)? {
        PRIVATE_MODE
    } else {
        DEFAULT_MODE
    };
    for _attempt in 0..RETRY_BUDGET {
        let candidate = make_sibling_temp_path(host, state, target_path)?;
        let name = as_char_buf(host, Conv::FileName, &candidate)?;
        let fd = host.open_mode(
            c_str(&name),
            O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC,
            create_mode,
        )?;
        if fd >= 0 {
            let mode_bytes = as_char_buf(host, Conv::Libc, mode)?;
            let fp = host.fdopen(fd, c_str(&mode_bytes))?;
            let Some(fp) = fp else {
                let err = host.errno()?;
                host.close(fd)?;
                let name = as_char_buf(host, Conv::FileName, &candidate)?;
                host.unlink(c_str(&name))?;
                if let Some(error) = error {
                    let reason = strerror_text(host, err)?;
                    *error = format_s(
                        "fdopen failed for temp file '%s': %s",
                        &[candidate.units(), reason.units()],
                    )?;
                }
                return Ok(None);
            };
            if let Some(out) = temp_path_out {
                *out = candidate;
            }
            return Ok(Some(fp));
        }
        if host.errno()? != EEXIST {
            if let Some(error) = error {
                let errnum = host.errno()?;
                let reason = strerror_text(host, errnum)?;
                *error = format_s(
                    "Cannot create temp file '%s': %s",
                    &[candidate.units(), reason.units()],
                )?;
            }
            return Ok(None);
        }
    }
    if let Some(error) = error {
        *error = lit("Exhausted temp-file retry budget")?;
    }
    Ok(None)
}

/// `wxString ResolveSymlinkTarget( const wxString& aPath )`: the `realpath` of a symbolic link,
/// otherwise the path itself.
pub fn resolve_symlink_target<H: UnixHost + ?Sized>(
    host: &mut H,
    path: &WxString,
) -> Result<WxString> {
    let name = as_char_buf(host, Conv::FileName, path)?;
    let (rc, st) = host.lstat(c_str(&name))?;
    if rc != 0 || st.mode & S_IFMT != S_IFLNK {
        return units(path.units());
    }
    let name = as_char_buf(host, Conv::FileName, path)?;
    if let Some(resolved) = host.realpath_buf(c_str(&name))? {
        // The buffer holds PATH_MAX bytes, its NUL included.
        if resolved.len() >= PATH_MAX.unsigned_abs() as usize {
            return Err(UnixError::Host("bad reply realpath"));
        }
        return from_utf8(Some(&resolved));
    }
    units(path.units())
}

/// `bool FlushDirectory( const wxString& aDirPath )`: `fsync` the directory; a filesystem that
/// refuses directory descriptors or their `fsync` (`EINVAL`, `ENOTSUP`) counts as success.
pub fn flush_directory<H: UnixHost + ?Sized>(host: &mut H, dir_path: &WxString) -> Result<bool> {
    let name = as_char_buf(host, Conv::FileName, dir_path)?;
    let fd = host.open(c_str(&name), O_RDONLY | O_DIRECTORY)?;
    if fd < 0 {
        let err = host.errno()?;
        if err == EINVAL {
            return Ok(true);
        }
        return Ok(host.errno()? == ENOTSUP);
    }
    let rc = host.fsync(fd)?;
    let err = host.errno()?;
    host.close(fd)?;
    Ok(rc == 0 || err == EINVAL)
}

/// `bool AtomicRename( const wxString& aSrc, const wxString& aDst, wxString* aError )`.
pub fn atomic_rename<H: UnixHost + ?Sized>(
    host: &mut H,
    src: &WxString,
    dst: &WxString,
    error: Option<&mut WxString>,
) -> Result<bool> {
    let src = as_char_buf(host, Conv::FileName, src)?;
    let dst = as_char_buf(host, Conv::FileName, dst)?;
    if host.rename(c_str(&src), c_str(&dst))? == 0 {
        return Ok(true);
    }
    if let Some(error) = error {
        let errnum = host.errno()?;
        *error = strerror_text(host, errnum)?;
    }
    Ok(false)
}

/// `wxFileName( fullpath ).GetPath()` in the native (Unix) format with the default flags
/// (`wxPATH_GET_VOLUME`, no trailing separator): `SplitPath`'s path part (everything before
/// the last `/`, or `/` itself for a file in the root) split by `SetPath` into its non-empty
/// components, joined with `/` after a leading `/` when the path is absolute. The volume is
/// always empty on Unix.
pub fn file_name_path(fullpath: &[WChar]) -> Result<WxString> {
    let slash = WChar::from(b'/');
    let path = match fullpath.iter().rposition(|&u| u == slash) {
        None => WxString::new(),
        Some(0) => units(&[slash])?,
        Some(last) => mid(fullpath, 0, Some(last))?,
    };
    if path.units().is_empty() {
        return Ok(WxString::new());
    }
    let relative = path.units().first() != Some(&slash);
    let mut out: Vec<WChar> = Vec::new();
    if !relative {
        out.push(slash);
    }
    let mut first = true;
    for dir in path
        .units()
        .split(|&u| u == slash)
        .filter(|d| !d.is_empty())
    {
        if !first {
            out.push(slash);
        }
        reserve(&mut out, dir.len())?;
        out.extend_from_slice(dir);
        first = false;
    }
    units(&out)
}

/// `bool CommitTempFile( const wxString& aTempPath, const wxString& aTargetPath,
/// wxString* aError )`: copy an existing target's permissions to the temporary file, rename it
/// over the target, restore the target's attributes, then flush the containing directory.
pub fn commit_temp_file<H: UnixHost + ?Sized>(
    host: &mut H,
    temp_path: &WxString,
    target_path: &WxString,
    error: Option<&mut WxString>,
) -> Result<bool> {
    let mut snapshot = Default::default();
    let target_exists = host.wx_file_exists(target_path)?;
    if target_exists {
        snapshot = unix_io::capture_target_attributes(target_path);
        if !unix_io::duplicate_permissions(host, target_path, temp_path)? {
            host.wx_log_trace(
                ATOMIC_SAVE_TRACE,
                Trace::CopyPermissions {
                    target: target_path.units(),
                    temp: temp_path.units(),
                },
            )?;
        }
    }
    let mut rename_error = WxString::new();
    let renamed = atomic_rename(host, temp_path, target_path, Some(&mut rename_error))?;
    if target_exists && !unix_io::apply_target_attributes(target_path, &snapshot) {
        // ApplyTargetAttributes returns true on this platform; the branch is kept as written.
        host.wx_log_warning(Warning::RestoreAttributes {
            target: target_path.units(),
        })?;
    }
    if !renamed {
        if let Some(error) = error {
            *error = format_s(
                "Cannot rename temp file over '%s': %s",
                &[target_path.units(), rename_error.units()],
            )?;
        }
        return Ok(false);
    }
    let mut dir_path = file_name_path(target_path.units())?;
    if dir_path.units().is_empty() {
        dir_path = lit(".")?;
    }
    if !flush_directory(host, &dir_path)? {
        if let Some(error) = error {
            *error = format_s("Cannot flush directory '%s' to disk", &[dir_path.units()])?;
        }
        return Ok(false);
    }
    Ok(true)
}

/// `bool AtomicWriteFile( const wxString& aTargetPath, const void* aData, size_t aSize,
/// wxString* aError )`: write `data` to a sibling temporary file of the symlink-resolved target,
/// flush and close it, then commit it over the target. A failure removes the temporary file.
pub fn atomic_write_file<H: UnixHost + ?Sized>(
    host: &mut H,
    state: &mut CommonIo,
    target_path: &WxString,
    data: &[u8],
    mut error: Option<&mut WxString>,
) -> Result<bool> {
    let target = resolve_symlink_target(host, target_path)?;
    let mut temp_path = WxString::new();
    let mode = lit("wb")?;
    let fp = open_unique_sibling_temp_file(
        host,
        state,
        &target,
        &mode,
        Some(&mut temp_path),
        error.as_deref_mut(),
    )?;
    let Some(fp) = fp else {
        return Ok(false);
    };
    // aSize is the reference's 64-bit size_t.
    let size = data.len() as u64;
    if size > 0 && host.fwrite(data, 1, size, fp)? != size {
        if let Some(error) = error {
            *error = format_s("Write failed to '%s'", &[temp_path.units()])?;
        }
        host.fclose(fp)?;
        host.wx_remove_file(&temp_path)?;
        return Ok(false);
    }
    if !unix_io::flush_to_disk(host, Some(fp))? {
        if let Some(error) = error {
            *error = format_s("fsync failed on '%s'", &[temp_path.units()])?;
        }
        host.fclose(fp)?;
        host.wx_remove_file(&temp_path)?;
        return Ok(false);
    }
    if host.fclose(fp)? != 0 {
        let err = host.errno()?;
        if let Some(error) = error {
            let reason = strerror_text(host, err)?;
            *error = format_s(
                "Cannot close temp file '%s': %s",
                &[temp_path.units(), reason.units()],
            )?;
        }
        host.wx_remove_file(&temp_path)?;
        return Ok(false);
    }
    if !commit_temp_file(host, &temp_path, &target, error)? {
        // wxLogNull logNoise: logging is disabled for the removal, then restored.
        let previous = host.wx_enable_logging(false)?;
        host.wx_remove_file(&temp_path)?;
        host.wx_enable_logging(previous)?;
        return Ok(false);
    }
    Ok(true)
}

/// `void MAPPED_FILE::readIntoBuffer( const wxString& aFileName )`: read the whole file into
/// `m_fallbackBuffer`. `Ok(Ok(buffer))` is the buffer `m_data` and `m_size` then describe; a
/// thrown `std::runtime_error` is the inner `Err`.
///
/// `m_fallbackBuffer.resize( len )` of a length the reference cannot allocate throws
/// `std::bad_alloc`, reported as [`UnixError::Alloc`].
pub fn read_into_buffer<H: UnixHost + ?Sized>(
    host: &mut H,
    file_name: &WxString,
) -> Result<core::result::Result<Vec<u8>, RuntimeError>> {
    // wxFopen( aFileName, wxS( "rb" ) ) is fopen( aFileName.fn_str(), mode.fn_str() ).
    let path = as_char_buf(host, Conv::FileName, file_name)?;
    let mode = as_char_buf(host, Conv::FileName, &lit("rb")?)?;
    let Some(fp) = host.fopen(c_str(&path), c_str(&mode))? else {
        return Ok(Err(runtime_error(host, b"Cannot open file: ", file_name)?));
    };
    host.fseek(fp, 0, SEEK_END)?;
    let len = host.ftell(fp)?;
    if len < 0 {
        host.fclose(fp)?;
        return Ok(Err(runtime_error(
            host,
            b"Cannot determine file size: ",
            file_name,
        )?));
    }
    // static_cast<size_t>( len ): a non-negative long, so exact in the 64-bit size_t.
    let size = len as u64;
    let length = usize::try_from(size).map_err(|_| UnixError::Alloc)?;
    let mut buffer: Vec<u8> = Vec::new();
    reserve(&mut buffer, length)?;
    buffer.resize(length, 0);
    host.fseek(fp, 0, SEEK_SET)?;
    let (bytes_read, bytes) = host.fread(1, size, fp)?;
    if bytes.len() > length {
        return Err(UnixError::Host("fread stored more bytes than requested"));
    }
    if let Some(prefix) = buffer.get_mut(..bytes.len()) {
        prefix.copy_from_slice(&bytes);
    }
    host.fclose(fp)?;
    if bytes_read != size {
        return Ok(Err(runtime_error(
            host,
            b"Failed to read file: ",
            file_name,
        )?));
    }
    Ok(Ok(buffer))
}

/// `bool FILE_LOCK::IsOpen() const`.
pub fn file_lock_is_open(lock: &FileLock) -> bool {
    lock.fd() >= 0
}

/// `void FILE_LOCK::Release()`: close the descriptor (which drops the lock), then forget the
/// state.
pub fn file_lock_release<H: UnixHost + ?Sized>(host: &mut H, lock: &mut FileLock) -> Result<()> {
    let mut fd = lock.fd();
    if file_lock_is_open(lock) {
        host.close(fd)?;
        fd = -1;
    }
    lock.set_members(fd, FileLockState::None);
    Ok(())
}

/// `STATE FILE_LOCK::Acquire( const wxString& aPath, bool& aCreated )`: open (creating it
/// exclusively when it is new) and try to take the exclusive lock without blocking; a file
/// that cannot be opened for writing is opened read-only to report its owner.
pub fn file_lock_acquire<H: UnixHost + ?Sized>(
    host: &mut H,
    lock: &mut FileLock,
    path: &WxString,
    created: &mut bool,
) -> Result<FileLockState> {
    file_lock_release(host, lock)?;
    let name = as_char_buf(host, Conv::FileName, path)?;
    let mut fd = host.open_mode(
        c_str(&name),
        O_RDWR | O_CREAT | O_EXCL | O_CLOEXEC,
        DEFAULT_MODE,
    )?;
    *created = fd >= 0;
    if !*created {
        let name = as_char_buf(host, Conv::FileName, path)?;
        fd = host.open(c_str(&name), O_RDWR | O_CLOEXEC)?;
    }
    if fd < 0 {
        let name = as_char_buf(host, Conv::FileName, path)?;
        let read_only = host.open(c_str(&name), O_RDONLY | O_CLOEXEC)?;
        let state = if read_only >= 0 {
            FileLockState::Unsupported
        } else {
            lock.state()
        };
        lock.set_members(read_only, state);
        return Ok(lock.state());
    }
    lock.set_members(fd, lock.state());
    let state = if host.flock(fd, LOCK_EX | LOCK_NB)? == 0 {
        FileLockState::Held
    } else if host.errno()? == EWOULDBLOCK {
        FileLockState::Busy
    } else {
        FileLockState::Unsupported
    };
    lock.set_members(fd, state);
    Ok(lock.state())
}

/// `bool FILE_LOCK::OpenForInspect( const wxString& aPath, bool& aHeldByAnother )`: open
/// read-only and briefly take the lock to learn whether another process holds it; the state
/// stays `NONE`.
pub fn file_lock_open_for_inspect<H: UnixHost + ?Sized>(
    host: &mut H,
    lock: &mut FileLock,
    path: &WxString,
    held_by_another: &mut bool,
) -> Result<bool> {
    file_lock_release(host, lock)?;
    *held_by_another = false;
    let name = as_char_buf(host, Conv::FileName, path)?;
    let fd = host.open(c_str(&name), O_RDONLY | O_CLOEXEC)?;
    lock.set_members(fd, lock.state());
    if fd < 0 {
        return Ok(false);
    }
    if host.flock(fd, LOCK_EX | LOCK_NB)? == 0 {
        host.flock(fd, LOCK_UN)?;
    } else if host.errno()? == EWOULDBLOCK {
        *held_by_another = true;
    }
    Ok(true)
}

/// `bool FILE_LOCK::ReadAll( std::string& aContents ) const`: the whole file from its start,
/// read in 4096-byte chunks until `read` returns zero or fails. `aContents` is cleared only
/// once the descriptor is open and rewound.
pub fn file_lock_read_all<H: UnixHost + ?Sized>(
    host: &mut H,
    lock: &FileLock,
    contents: &mut Vec<u8>,
) -> Result<bool> {
    if !file_lock_is_open(lock) || host.lseek(lock.fd(), 0, SEEK_SET)? < 0 {
        return Ok(false);
    }
    contents.clear();
    let bytes = loop {
        let (bytes, data) = host.read(lock.fd(), READ_CHUNK)?;
        if bytes <= 0 {
            break bytes;
        }
        let count = usize::try_from(bytes).map_err(|_| UnixError::Host("read"))?;
        let Some(chunk) = data.get(..count) else {
            return Err(UnixError::Host("read stored fewer bytes than it returned"));
        };
        reserve(contents, count)?;
        contents.extend_from_slice(chunk);
    };
    Ok(bytes >= 0)
}

/// `bool FILE_LOCK::Rewrite( const std::string& aContents )`: truncate, rewind and write all of
/// `aContents`, retrying short writes; a write that stores nothing or fails ends it.
pub fn file_lock_rewrite<H: UnixHost + ?Sized>(
    host: &mut H,
    lock: &mut FileLock,
    contents: &[u8],
) -> Result<bool> {
    if !file_lock_is_open(lock)
        || host.ftruncate(lock.fd(), 0)? < 0
        || host.lseek(lock.fd(), 0, SEEK_SET)? < 0
    {
        return Ok(false);
    }
    let mut written = 0usize;
    while written < contents.len() {
        let rest = contents.get(written..).unwrap_or(&[]);
        let bytes = host.write(lock.fd(), rest)?;
        if bytes <= 0 {
            return Ok(false);
        }
        let count = usize::try_from(bytes).map_err(|_| UnixError::Host("write"))?;
        if count > rest.len() {
            return Err(UnixError::Host("write stored more bytes than it was given"));
        }
        written += count;
    }
    Ok(true)
}

/// `~FILE_LOCK()`: `Release()`.
pub fn file_lock_destroy<H: UnixHost + ?Sized>(host: &mut H, mut lock: FileLock) -> Result<()> {
    file_lock_release(host, &mut lock)
}

/// `FILE_LOCK& operator=( FILE_LOCK&& aOther ) noexcept` for distinct objects: release this
/// lock, take the other's descriptor and state, and leave the other closed with state `NONE`.
pub fn file_lock_move_assign<H: UnixHost + ?Sized>(
    host: &mut H,
    lock: &mut FileLock,
    other: &mut FileLock,
) -> Result<()> {
    file_lock_release(host, lock)?;
    // m_fd = aOther.m_fd; aOther.m_fd = -1; m_state = aOther.m_state;
    // aOther.m_state = STATE::NONE;
    lock.set_members(other.fd(), other.state());
    other.set_members(-1, FileLockState::None);
    Ok(())
}

/// The `this == &aOther` branch of `operator=( FILE_LOCK&& )`: a self-move returns at once and
/// leaves the lock unchanged.
pub fn file_lock_move_assign_self(_lock: &mut FileLock) {}

/// `FILE_LOCK( FILE_LOCK&& aOther ) noexcept`: a default-constructed lock (`m_fd = -1`,
/// `m_state = NONE`) move-assigned from `aOther`.
pub fn file_lock_move_construct<H: UnixHost + ?Sized>(
    host: &mut H,
    other: &mut FileLock,
) -> Result<FileLock> {
    let mut lock = FileLock::new();
    file_lock_move_assign(host, &mut lock, other)?;
    Ok(lock)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str) -> Vec<WChar> {
        text.bytes().map(WChar::from).collect()
    }

    #[test]
    fn get_path_matches_wx_split() {
        for (full, path) in [
            ("a.txt", ""),
            ("/a.txt", "/"),
            ("//a.txt", "/"),
            ("/d/a.txt", "/d"),
            ("d/a.txt", "d"),
            ("d//e/a", "d/e"),
            ("/d/e/", "/d/e"),
            ("./a", "."),
            ("a/", "a"),
            ("/", "/"),
        ] {
            assert_eq!(
                file_name_path(&w(full)).map(|p| p.units().to_vec()),
                Ok(w(path)),
                "{full}"
            );
        }
    }

    #[test]
    fn formatting() {
        assert_eq!(decimal(0), w("0"));
        assert_eq!(decimal(u32::MAX), w("4294967295"));
        let mut a = w("x");
        a.push(0);
        a.push(WChar::from(b'y'));
        assert_eq!(
            format_s("'%s' %s", &[&a, &w("e")]).map(|s| s.units().to_vec()),
            Ok(w("'x' e"))
        );
    }
}

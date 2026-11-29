// SPDX-License-Identifier: GPL-3.0-or-later
//! The nng library calls `KINNG_REQUEST_SERVER` makes, as a typed host.
//!
//! `kinng.cpp` calls eight nng functions: `nng_rep0_open`, `nng_listener_create`,
//! `nng_socket_set_ms`, `nng_listener_start`, `nng_recv`, `nng_free`, `nng_send` and
//! `nng_close`, and traces through `wxLogTrace`. [`NngHost`] has one method per nng function,
//! called with exactly the arguments the C++ passes and in the same order; [`LogTrace`] is
//! `wxLogTrace`. What nng does with a call (sockets, the IPC transport, REP0 request tracking,
//! receive timeouts) is the host's behaviour and is not re-implemented here.
//!
//! The method shapes follow the C API so a native host can sit behind them: a REP0 listener over
//! the IPC transport (Unix socket / Windows named pipe) speaking the framing that
//! `embeint-ipc`'s `nng` module already implements for REQ0. Return codes are nng's `nng_errno`
//! values (KiCad compares one with [`NNG_ETIMEDOUT`] and formats the others into its traces), so
//! such a host maps its I/O outcomes to them. Handles are the host's own types.

use core::num::NonZeroI32;

/// `NNG_ETIMEDOUT` (`enum nng_errno_enum` in `nng/nng.h`): the status `nng_recv` returns when the
/// receive timeout expires. The listener loops on it.
pub const NNG_ETIMEDOUT: i32 = 5;
/// `NNG_FLAG_ALLOC` (`nng/nng.h`, `1u`): `nng_recv` allocates the buffer, freed with `nng_free`.
pub const NNG_FLAG_ALLOC: i32 = 1;
/// `NNG_OPT_RECVTIMEO` (`nng/nng.h`): the receive timeout option name.
pub const NNG_OPT_RECVTIMEO: &str = "recv-timeout";

/// An nng call's status: `Ok` for 0, otherwise the nonzero `nng_errno` value it returned.
pub type NngStatus = Result<(), NonZeroI32>;

/// `size_t` on the reference target (LP64 Linux; also LLP64 Windows): the size `nng_recv`
/// reports and `nng_free` receives, carried losslessly on every Rust target. On a 32-bit target
/// such as wasm32 a size above `usize::MAX` is still reported, compared and passed back; only a
/// read of that many bytes is impossible there, and the host contract excludes it.
pub type NngSize = u64;

/// What `nng_recv( socket, &buf, &sz, NNG_FLAG_ALLOC )` left: its return value and the two
/// output parameters. KiCad declares `buf = nullptr` and `sz = 0` before the call, so a host that
/// writes neither leaves `buffer: None` and `size: 0`.
///
/// Host contract (the C++ evaluation is undefined otherwise): when `status` is `Ok`, either
/// `buffer` is `Some` with at least `size` readable bytes, or `buffer` is `None` and `size` is 0.
/// On an error status the buffer, if any, is only passed back to [`NngHost::free`], with any
/// `size` (KiCad neither reads it nor allocates by it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Received<B> {
    pub status: NngStatus,
    pub buffer: Option<B>,
    pub size: NngSize,
}

/// The nng functions `kinng.cpp` calls. Each method names its C function and the KiCad call.
pub trait NngHost {
    /// `nng_socket` (a value type KiCad copies).
    type Socket: Copy;
    /// `nng_listener` (a value type KiCad copies).
    type Listener: Copy;
    /// A message buffer `nng_recv` allocated with `NNG_FLAG_ALLOC`.
    type Buffer;

    /// `nng_rep0_open( &socket )`. `Ok` carries the socket written on success.
    fn rep0_open(&mut self) -> Result<Self::Socket, NonZeroI32>;

    /// `nng_listener_create( &listener, socket, m_socketUrl.c_str() )`. `url` is the C string
    /// the call receives: the URL's bytes up to, not including, its first NUL.
    fn listener_create(
        &mut self,
        socket: Self::Socket,
        url: &[u8],
    ) -> Result<Self::Listener, NonZeroI32>;

    /// `nng_socket_set_ms( socket, NNG_OPT_RECVTIMEO, 500 )`. KiCad ignores the result.
    fn socket_set_ms(&mut self, socket: Self::Socket, option: &str, duration: i32) -> NngStatus;

    /// `nng_listener_start( listener, 0 )`.
    fn listener_start(&mut self, listener: Self::Listener, flags: i32) -> NngStatus;

    /// `nng_recv( socket, &buf, &sz, NNG_FLAG_ALLOC )`. A native host blocks here for at most
    /// the receive timeout and then reports [`NNG_ETIMEDOUT`].
    fn recv(&mut self, socket: Self::Socket, flags: i32) -> Received<Self::Buffer>;

    /// The `size` bytes at `buffer` (what `m_sharedMessage.assign( buf, sz )` reads). Called
    /// only for a successful [`NngHost::recv`], which guarantees at least `size` bytes.
    fn buffer_bytes<'a>(&'a self, buffer: &'a Self::Buffer, size: NngSize) -> &'a [u8];

    /// `nng_free( buf, sz )`. `None` is a null `buf`, which KiCad passes after a successful
    /// receive that left it null.
    fn free(&mut self, buffer: Option<Self::Buffer>, size: NngSize);

    /// `nng_send( socket, data, length, 0 )` with the pending reply's bytes.
    fn send(&mut self, socket: Self::Socket, data: &[u8], flags: i32) -> NngStatus;

    /// `nng_close( socket )`. KiCad ignores the result.
    fn close(&mut self, socket: Self::Socket) -> NngStatus;
}

/// `wxLogTrace( TraceNng, message )`: one trace with the `KINNG` mask. Whether the message is
/// shown (the `WXTRACE` mask) is wx's behaviour, not KiCad's; the message text is KiCad's.
pub trait LogTrace {
    fn log_trace(&mut self, mask: &str, message: &str);
}

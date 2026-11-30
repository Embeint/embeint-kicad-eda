// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/compositor.h` (unit `include.gal.application.pure.p001`): the interface of the
//! multi-target renderers that draw into buffers and composite them into one image.
//!
//! `KIGFX::COMPOSITOR` is an abstract class: its data members and constructor are
//! [`CompositorBase`], its pure virtual members the [`Compositor`] trait, which the OpenGL and
//! Cairo compositors implement over their toolkit state. The virtual destructor's body is
//! empty; dropping a `Box<dyn Compositor>` runs the implementation's own destructor, as
//! `delete` through a `COMPOSITOR*` does.

use crate::color4d::Color4D;

/// The data members of `COMPOSITOR` (both protected), which an implementation embeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompositorBase {
    /// `m_width`: width of the buffer (in pixels).
    pub m_width: u32,
    /// `m_height`: height of the buffer (in pixels).
    pub m_height: u32,
}

impl CompositorBase {
    /// `COMPOSITOR()`: `m_width( 0 ), m_height( 0 )`.
    pub const fn new() -> Self {
        Self {
            m_width: 0,
            m_height: 0,
        }
    }
}

impl Default for CompositorBase {
    fn default() -> Self {
        Self::new()
    }
}

/// The pure virtual members of `COMPOSITOR`, in declaration order.
pub trait Compositor {
    /// The embedded [`CompositorBase`].
    fn base(&self) -> &CompositorBase;

    /// The embedded [`CompositorBase`], for the protected members an implementation writes.
    fn base_mut(&mut self) -> &mut CompositorBase;

    /// `Initialize()`: perform primary initialization, necessary to use the object.
    fn initialize(&mut self);

    /// `Resize( aWidth, aHeight )`: clear the state, so that it has to be reinitialized with
    /// the new framebuffer dimensions (in pixels).
    fn resize(&mut self, width: u32, height: u32);

    /// `CreateBuffer()`: prepare a new buffer that may be used as a rendering target; its
    /// handle, or 0 on failure.
    fn create_buffer(&mut self) -> u32;

    /// `GetBuffer() const`: the currently used buffer handle.
    fn get_buffer(&self) -> u32;

    /// `SetBuffer( aBufferHandle )`: render the following drawing into that buffer, or
    /// directly to the display for 0.
    fn set_buffer(&mut self, buffer_handle: u32);

    /// `ClearBuffer( aColor )`: clear the buffer selected by `SetBuffer()`.
    fn clear_buffer(&mut self, color: &Color4D);

    /// `Begin()`: called at the beginning of each frame.
    fn begin(&mut self);

    /// `DrawBuffer( aBufferHandle )`: draw that buffer to the output buffer.
    fn draw_buffer(&mut self, buffer_handle: u32);

    /// `Present()`: present the output buffer to the screen.
    fn present(&mut self);
}

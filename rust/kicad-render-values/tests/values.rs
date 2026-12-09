// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_render_values::{trackball::Memory, ColorRgba, Error, Image, OrphanContext};
#[test]
fn three_byte_color_retains_undefined_alpha_until_written() -> kicad_render_values::Result<()> {
    let mut c = ColorRgba::rgb([1, 127, 255]);
    assert_eq!(c.floats(), Err(Error::Undefined));
    c.alpha = Some(0);
    assert_eq!(c.bytes(), Ok([1, 127, 255, 0]));
    assert_eq!(ColorRgba::default().bytes(), Ok([0; 4]));
    Ok(())
}
#[test]
fn color_cast_precedes_clamp() -> kicad_render_values::Result<()> {
    assert_eq!(
        ColorRgba::float_rgba([-2.0, 0.5, 2.0, -0.0]).and_then(ColorRgba::bytes),
        Ok([0, 127, 255, 0])
    );
    assert_eq!(ColorRgba::float_rgba([f32::NAN; 4]), Err(Error::Undefined));
    assert_eq!(
        ColorRgba::blend(&[
            ColorRgba::rgba([1; 4]),
            ColorRgba::rgba([2; 4]),
            ColorRgba::rgba([2; 4])
        ])
        .and_then(ColorRgba::bytes),
        Ok([1; 4])
    );
    Ok(())
}
#[test]
fn image_constructor_keeps_unsigned_product_and_zeroed_storage() -> kicad_render_values::Result<()>
{
    let i = Image::new(0x80000001, 2)?;
    assert_eq!((i.width(), i.height()), (0x80000001, 2));
    assert_eq!(i.buffer(), [0, 0]);
    let empty = Image::new(u32::MAX, 0)?;
    assert_eq!(empty.width(), u32::MAX);
    assert!(empty.buffer().is_empty());
    assert!(Image::new(4096, 4096).is_err());
    Ok(())
}
#[test]
fn scope_destruction_restores_its_own_previous_value_even_out_of_order(
) -> kicad_render_values::Result<()> {
    let mut ctx = OrphanContext::default();
    let a = ctx.enter();
    let b = ctx.enter();
    assert!(ctx.active());
    ctx.leave(a);
    assert!(!ctx.active());
    ctx.leave(b);
    assert!(ctx.active());
    assert!(!OrphanContext::default().active());
    Ok(())
}
#[test]
fn partial_copy_uses_the_source_loop_order() -> kicad_render_values::Result<()> {
    let mut m = Memory::new(vec![1.0, 2.0, 3.0, 4.0])?;
    m.copy(0, 1)?;
    assert_eq!(m.values(), [1.0; 4]);
    let old = m.values().to_vec();
    assert_eq!(m.copy(0, 2), Err(Error::Bounds));
    assert_eq!(m.values(), old);
    Ok(())
}
#[test]
fn quaternion_counter_and_squared_norm_follow_the_source() -> kicad_render_values::Result<()> {
    let mut m = Memory::new(vec![
        1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
    ])?;
    for _ in 0..97 {
        m.add_quats(0, 4, 8)?;
    }
    assert_eq!(&m.values()[8..12], &[1.0, 1.0, -1.0, 1.0]);
    m.add_quats(0, 4, 8)?;
    assert_eq!(&m.values()[8..12], &[0.25, 0.25, -0.25, 0.25]);
    m.add_quats(0, 4, 8)?;
    assert_eq!(&m.values()[8..12], &[1.0, 1.0, -1.0, 1.0]);
    let mut second = Memory::new(m.values().to_vec())?;
    second.add_quats(0, 4, 8)?;
    assert_eq!(&second.values()[8..12], &[1.0, 1.0, -1.0, 1.0]);
    Ok(())
}
#[test]
fn matrix_checks_the_actual_finite_conversion_domain() -> kicad_render_values::Result<()> {
    use kicad_render_values::trackball::matrix;
    assert_eq!(matrix([1e30; 4]), Err(Error::Undefined));
    assert!(matrix([f64::INFINITY; 4]).is_ok());
    let identity = matrix([0.0, 0.0, 0.0, 1.0])?;
    assert_eq!(identity[0][0], 1.0);
    assert_eq!(identity[3], [0.0, 0.0, 0.0, 1.0]);
    Ok(())
}

#[test]
fn scope_drop_restores_state_without_an_explicit_leave_call() -> kicad_render_values::Result<()> {
    let mut ctx = OrphanContext::default();
    {
        let _scope = ctx.enter();
        assert!(ctx.active());
    }
    assert!(!ctx.active());
    Ok(())
}

#[test]
fn vector_add_keeps_the_inlined_x_nan_destination() -> kicad_render_values::Result<()> {
    let a = f64::from_bits(0xfff8123456789abc);
    let b = f64::from_bits(0x7ff123456789abcd);
    let mut m = Memory::new(vec![a, a, a, b, b, b, a, a, a, a])?;
    m.binary(0, 3, 6, false)?;
    assert_eq!(
        m.values()[6..9]
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        [0x7ff923456789abcd, 0xfff8123456789abc, 0xfff8123456789abc]
    );
    Ok(())
}

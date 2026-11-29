// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_math::math_util::{
    format_printf, kimath_log_debug, kimath_log_overflow, printf_f, rescale_i32,
    rescale_i64_int128, rounded_hypot_wide, LogArgument, LogEvent, MathUtilError, RecordingLog,
    WxAssertCall, WxLogCall, PINNED_LOG, UNIT,
};

#[test]
fn hypot_rounds_and_preserves_both_unsigned_wraps() {
    assert_eq!(rounded_hypot_wide(3, 4), 5);
    assert_eq!(rounded_hypot_wide(1, 1), 1);
    assert_eq!(rounded_hypot_wide(2, 2), 3);
    assert_eq!(
        rounded_hypot_wide(1 << 63, 1 << 63),
        13_043_817_825_332_782_212
    );
    assert_eq!(rounded_hypot_wide(u64::MAX, (1 << 32) - 1), u64::MAX);
    assert_eq!(rounded_hypot_wide(u64::MAX, 1 << 32), 0);
    assert_eq!(
        rounded_hypot_wide(u64::MAX, u64::MAX),
        18_446_744_073_709_551_614
    );
    assert_eq!(rounded_hypot_wide(0, 0), 0);
}

#[test]
fn rescale_negative_halfways_odd_divisors_and_amplification() {
    for (n, v, d, expected) in [
        (1, 1, 2, 1),
        (-1, 1, 2, -1),
        (1, 1, -2, -1),
        (-1, 1, -2, 1),
        (1, -4, 3, -1),
        (1, 4, -3, -1),
        (7, 20, 2, 70),
    ] {
        assert_eq!(rescale_i32(n, v, d), Ok(expected));
        assert_eq!(
            rescale_i64_int128(n.into(), v.into(), d.into()),
            Ok(expected.into())
        );
    }
}

#[test]
fn signed_narrowing_is_observable_not_saturated_or_refused() {
    assert_eq!(rescale_i32(i32::MIN, -1, 1), Ok(i32::MIN));
    assert_eq!(rescale_i32(i32::MIN, i32::MIN, 1), Ok(0));
    assert_eq!(rescale_i64_int128(i64::MIN, -1, 1), Ok(i64::MIN));
    assert_eq!(rescale_i64_int128(i64::MIN, i64::MIN, 1), Ok(0));
    assert_eq!(rescale_i64_int128(i64::MIN, 1, i64::MIN), Ok(1));
}

#[test]
fn undefined_divisions_and_missing_host_effects_are_typed() {
    assert_eq!(rescale_i32(0, 0, 0), Err(MathUtilError::ZeroDenominator));
    assert_eq!(
        rescale_i64_int128(i64::MIN, i64::MIN, 0),
        Err(MathUtilError::ZeroDenominator)
    );
    // The production host defers at the first wx call each body makes.
    assert_eq!(
        kimath_log_debug(&PINNED_LOG, "%lld", &[]),
        Err(MathUtilError::Unported {
            upstream: "wxLog::IsLevelEnabled",
            unit: UNIT
        })
    );
    assert_eq!(
        kimath_log_overflow(&PINNED_LOG, f64::INFINITY, "i"),
        Err(MathUtilError::Unported {
            upstream: "wxOnAssert",
            unit: UNIT
        })
    );
}

#[test]
fn overflow_formats_the_value_and_type_name_and_returns_after_the_assertion() {
    let log = RecordingLog::default();
    let cases: [(f64, &str, &str); 11] = [
        (f64::INFINITY, "i", "inf to i"),
        (f64::NEG_INFINITY, "l", "-inf to l"),
        (f64::NAN, "i", "nan to i"),
        (-f64::NAN, "i", "-nan to i"),
        (-0.0, "i", "-0.000000 to i"),
        (2147483647.5, "i", "2147483647.500000 to i"),
        (0.0078125, "j", "0.007812 to j"),
        (0.0234375, "j", "0.023438 to j"),
        (-1e-10, "x", "-0.000000 to x"),
        (1e22, "a\0b", "10000000000000000000000.000000 to a"),
        (1.0, "\u{e9}", "1.000000 to "),
    ];
    for (value, name, text) in cases {
        assert_eq!(kimath_log_overflow(&log, value, name), Ok(()));
        assert_eq!(
            log.events().last(),
            Some(&LogEvent::Assert(WxAssertCall {
                line: 58,
                function: "kimathLogOverflow",
                condition: "\"Assert failure\"",
                message: format!("\n\nOverflow converting value {text}."),
            }))
        );
    }
    assert_eq!(log.events().len(), cases.len());
    assert_eq!(printf_f(f64::MAX).len(), 309 + 7);
    assert_eq!(printf_f(5e-324), "0.000000");
}

#[test]
fn debug_logs_a_warning_only_when_the_debug_level_is_enabled() {
    let args = [
        LogArgument::Signed(i64::MIN),
        LogArgument::Signed(-1),
        LogArgument::Signed(i64::MAX),
        LogArgument::Signed(7),
    ];
    let format = "Overflow in rescale (%lld * %lld + %lld) / %lld";
    let log = RecordingLog::default();
    assert_eq!(kimath_log_debug(&log, format, &args), Ok(()));
    assert_eq!(
        log.events(),
        [LogEvent::Log(WxLogCall {
            level: 2,
            message: "Overflow in rescale (-9223372036854775808 * -1 + 9223372036854775807) / 7"
                .into(),
            line: 48,
            function: "kimathLogDebug",
            component: "",
        })]
    );
    // Below wxLOG_Debug, or with logging disabled, nothing is formatted, so a missing
    // argument is never read either.
    for log in [RecordingLog::new(5, true), RecordingLog::new(10000, false)] {
        assert_eq!(kimath_log_debug(&log, "%lld %f", &[]), Ok(()));
        assert_eq!(log.events(), []);
    }
    assert_eq!(
        kimath_log_debug(&RecordingLog::new(6, true), "%lld", &[]),
        Err(MathUtilError::UndefinedFormat)
    );
    assert_eq!(
        format_printf(
            "%% %f %lld",
            &[LogArgument::Float(0.5), LogArgument::Signed(3)]
        ),
        Ok("% 0.500000 3".into())
    );
    assert_eq!(
        format_printf("%f", &[LogArgument::Signed(3)]),
        Err(MathUtilError::UndefinedFormat)
    );
    assert_eq!(
        format_printf("%d", &[LogArgument::Signed(3)]),
        Err(MathUtilError::UndefinedFormat)
    );
    // Excess arguments are evaluated but ignored.
    assert_eq!(
        format_printf("x", &[LogArgument::Signed(3)]),
        Ok("x".into())
    );
}

fn message(log: &RecordingLog) -> Option<String> {
    match log.events().as_slice() {
        [LogEvent::Log(call)] => Some(call.message.clone()),
        _ => None,
    }
}

/// The independent review's examples, which the pinned body evaluates (glibc 2.39 / wx 3.2.4).
#[test]
fn defined_debug_formats_are_formatted_not_refused() {
    let log = RecordingLog::default();
    assert_eq!(kimath_log_debug(&log, "\t", &[]), Ok(()));
    assert_eq!(message(&log).as_deref(), Some("\t"));
    let log = RecordingLog::default();
    assert_eq!(
        kimath_log_debug(&log, "%.3f", &[LogArgument::Float(1.25)]),
        Ok(())
    );
    assert_eq!(message(&log).as_deref(), Some("1.250"));
    // The C string ends at the NUL; the missing vararg is never read.
    let log = RecordingLog::default();
    assert_eq!(kimath_log_debug(&log, "hello\0%lld", &[]), Ok(()));
    assert_eq!(message(&log).as_deref(), Some("hello"));
    // Below wxLOG_Debug the format is never read, whatever it is.
    let log = RecordingLog::new(0, true);
    assert_eq!(kimath_log_debug(&log, "%s", &[]), Ok(()));
    assert_eq!(log.events(), []);
}

#[test]
fn printf_conversions_follow_glibc() {
    let f = LogArgument::Float;
    let i = LogArgument::Signed;
    for (format, args, expected) in [
        (
            "%#g|%#.2g|%g",
            vec![f(999999.5), f(99.5), f(999999.5)],
            "1.e+06|1.e+02|1e+06",
        ),
        ("%#g|%#.3g", vec![f(1e6), f(0.9995)], "1.00000e+06|1.00"),
        (
            "%.0a|%.1a|%A",
            vec![f(1.5), f(1.96875), f(-0.0)],
            "0x2p+0|0x2.0p+0|-0X0P+0",
        ),
        (
            "%a|%.0a",
            vec![f(5e-324), f(5e-324)],
            "0x0.0000000000001p-1022|0x0p-1022",
        ),
        (
            "%+05lld|%-#6llx|%#.0llo|%llb",
            vec![i(-3), i(255), i(0), i(5)],
            "-0003|0xff  |0|101",
        ),
        (
            "%'lld|%Illd|%'.1f",
            vec![i(1234567), i(-5), f(1234.25)],
            "1234567|-5|1234.2",
        ),
        ("%m|%#m|%-9m|%.3m", vec![], "Success|0|Success  |Suc"),
        ("%2$lld %1$f %%", vec![f(0.5), i(7)], "7 0.500000 %"),
        // glibc's positional parser fetches L and q integers as int.
        (
            "%1$qd|%1$Lx|%1$lld",
            vec![i((1 << 32) + 5)],
            "5|5|4294967301",
        ),
        (
            "%F|%-5e|%05f",
            vec![f(f64::INFINITY), f(-f64::NAN), f(f64::NAN)],
            "INF|-nan |  nan",
        ),
        ("%.1100f", vec![f(5e-324)], ""),
    ] {
        let result = format_printf(format, &args);
        if expected.is_empty() {
            assert!(result.is_ok_and(|m| m.len() == 1102), "{format}");
        } else {
            assert_eq!(result.as_deref(), Ok(expected), "{format}");
        }
    }
}

#[test]
fn printf_limits_follow_wx_and_glibc() {
    let one = [LogArgument::Signed(1)];
    // wx gives up at MAX_BUFFER_SIZE: the message would need 2^27 wide characters plus a NUL.
    // The length is known before anything is built.
    assert_eq!(format_printf("%134217728lld", &one).as_deref(), Ok(""));
    assert_eq!(
        format_printf(
            "%67108864lld%67108864lld",
            &[LogArgument::Signed(1), LogArgument::Signed(1)]
        )
        .as_deref(),
        Ok("")
    );
    // EOVERFLOW in an unnumbered format, ignored by the positional parser.
    assert_eq!(format_printf("%2147483648lld", &one).as_deref(), Ok(""));
    assert_eq!(
        format_printf("%1$2147483648lld|%1$.2147483648lld", &one).as_deref(),
        Ok("1|1")
    );
    assert_eq!(format_printf("%.2147483647lld", &one).as_deref(), Ok(""));
}

#[test]
fn undefined_printf_calls_are_typed() {
    let i = LogArgument::Signed;
    for format in [
        "%", "%y", "%#lld", "%'llx", "%5%", "%lm", "%hf", "%w7d", "%0$lld",
    ] {
        assert_eq!(
            format_printf(format, &[i(1)]),
            Err(MathUtilError::UndefinedConversion),
            "{format}"
        );
    }
    for (format, args) in [
        ("%d", vec![i(1)]),
        ("%ld", vec![i(1)]),
        ("%Lf", vec![LogArgument::Float(1.0)]),
        ("%s", vec![i(1)]),
        ("%*lld", vec![i(1), i(1)]),
        ("%llu", vec![i(-1)]),
        ("%2$lld", vec![i(1), i(2)]),
        ("%1$lld %lld", vec![i(1), i(2)]),
        ("%1$m", vec![i(1)]),
        ("%1$lld %1$qd", vec![i(1)]),
    ] {
        assert_eq!(
            format_printf(format, &args),
            Err(MathUtilError::UndefinedFormat),
            "{format}"
        );
    }
}

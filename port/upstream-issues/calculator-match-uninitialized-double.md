# Calculator matching reads failed conversion outputs

Reference: KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
`pcb_calculator/pcb_calculator_utils.cpp`, `findMatch`'s numeric pass.

`curr_value` and each `val` are uninitialized automatic doubles. The body ignores
`wxString::ToDouble`'s return status. wxWidgets 3.2.4 leaves its output untouched
when no character is consumed or `errno == ERANGE`; it does assign a successfully
parsed prefix even when the returned status is false because of trailing text.

A list containing `"1 label"` and value `"bad"` reaches an indeterminate
`curr_value`. A list containing `"bad label"` and value `"1.0"` reaches an
indeterminate `val`. Overflow and sufficiently tiny nonzero decimal strings can
also leave the output untouched. These inputs do not define a comparison result.
An earlier whole-string match or an empty list/sentinel can avoid the read.

The native adapter first checks the reached conversion domain using real
`ToDouble` calls with two distinct sentinels, then invokes the unchanged body on
defined inputs. The portable body retains optional outputs until the reached
comparison. It does not turn every false status into failure, initialize the
reference's doubles to zero, or reject unreachable later malformed rows.

Reproduce the guarded cases using the `indeterminate-*` controls in
`port/controls/materials-palettes.jsonl` and
`python port/oracle/test_materials_palettes_inputs.py <oracle>`.

Confirmation: source inspection and diagnostic wx3.2.9 execution establish the
uninitialized-read domain. The wx3.2.4 out-parameter contract was inspected in
`src/common/string.cpp`'s `WX_STRING_TO_X_TYPE_END`. Exact target execution remains
the hosted qualification gate. Nothing was submitted to upstream KiCad.

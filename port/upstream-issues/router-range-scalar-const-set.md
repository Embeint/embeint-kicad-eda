# Scalar RANGE::Set cannot instantiate

Status: confirmed at KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
`pcbnew/router/range.h:48`. This is a reference record for the port, not an upstream
submission or permission to alter the pinned source.

`RANGE<T>::Set(T,T) const` assigns `m_max` and `m_min`, neither declared mutable.
Instantiating the method for ordinary int or double fails with a const/read-only
member assignment diagnostic. Constructor, Grow and query instantiations compile.
A custom T whose assignment operator is const can compile the same template, so
the confirmed defect is the scalar specialization domain, not every possible T.

Reproduce against the unmodified exported pin:

```sh
python3 port/oracle/test_router_range_instantiation.py --source REFERENCE --compiler g++
```

The test compiles genuine header calls in temporary translation units. It checks
both int/double failures, positive Grow controls and the successful custom
const-assignable host. It does not patch the source or claim runtime comparisons
for a method that cannot instantiate. The portable scalar API omits an invented
mutable Set. The generic const-assignable domain remains an explicit missing owned
body in the partial unit; closing it requires a faithful generic type contract or
a separately reviewed future reference update.

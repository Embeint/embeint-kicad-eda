// SPDX-License-Identifier: GPL-3.0-or-later
// Whether PROPERTY_MANAGER::Instance() has constructed its function-local static, for the
// properties bootstrap executable (properties_p002_bootstrap.cpp).
//
// Instance() is defined in the pinned include/properties/property_mgr.h as
// { static PROPERTY_MANAGER pm; return pm; }. Under the Itanium C++ ABI (GCC and Clang on x86-64
// Linux, the only oracle targets) that static has a guard object named
// _ZGVZN16PROPERTY_MANAGER8InstanceEvE2pm whose first byte is nonzero once the initialisation
// has completed. This file does not include the header and never calls Instance(), so the only
// definition of the guard is the one the compiler emits wherever Instance() is used; it is read
// here, never written.

extern "C" const volatile unsigned char _ZGVZN16PROPERTY_MANAGER8InstanceEvE2pm;

namespace oracle
{
bool PropertyManagerConstructed()
{
    return _ZGVZN16PROPERTY_MANAGER8InstanceEvE2pm != 0;
}
} // namespace oracle

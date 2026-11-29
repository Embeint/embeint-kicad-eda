// SPDX-License-Identifier: GPL-3.0-or-later
// Probe for libs.kiplatform.include.kiplatform.application.thin.replacement.p001.
//
// The unchanged pinned libs/kiplatform/include/kiplatform/policy.h is compiled here with
// namespace KIPLATFORM renamed, so this translation unit can supply a GetPolicyEnumUInt body
// that returns a chosen value without defining or replacing the genuine KIPLATFORM symbol (the
// genuine Unix body, os/unix/policy.cpp, is linked into the oracle and always returns
// std::nullopt). The header text and its inline template GetPolicyEnum<T> are exactly the
// pinned bytes; only the namespace name differs. The template is thereby run on both of its
// branches: a stored value cast to T, and no value.
#include <wx/string.h>

#define KIPLATFORM KIPLATFORM_POLICY_HEADER_P001_PROBE
#include <kiplatform/policy.h>
#undef KIPLATFORM

#include "kiplatform_policy_header_probe.h"

#include <stdexcept>

namespace PROBE = KIPLATFORM_POLICY_HEADER_P001_PROBE;
using kiplatform_policy_header::PROBE_CALL;

namespace
{
// The single call in progress. The oracle answers one request at a time.
PROBE_CALL                   g_call;
std::optional<std::uint32_t> g_stored;
} // namespace


std::optional<std::uint32_t> PROBE::POLICY::GetPolicyEnumUInt( const wxString& aKey )
{
    g_call.calls++;
    g_call.key = std::wstring( aKey.wc_str(), aKey.length() );
    return g_stored;
}


PROBE_CALL kiplatform_policy_header::CallGetPolicyEnum( const std::string&                  aType,
                                                        const std::wstring&                 aKey,
                                                        const std::optional<std::uint32_t>& aStored )
{
    g_call = PROBE_CALL();
    g_stored = aStored;

    const wxString key( aKey.data(), aKey.size() );

    if( std::wstring( key.wc_str(), key.length() ) != aKey )
        throw std::logic_error( "wxString did not retain every key unit" );

    const bool known = VisitType( aType,
            [&]( auto aTag )
            {
                using T = decltype( aTag );
                g_call.value = Encode( PROBE::POLICY::GetPolicyEnum<T>( key ) );
            } );

    if( !known )
        throw std::logic_error( "unknown type reached the probe" );

    return g_call;
}

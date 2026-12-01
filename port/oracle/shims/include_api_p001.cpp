// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.api.application.pure.p001: the include/api headers of the
// pinned tree. The unit was extracted from fork source 3cd2c9afc6, whose api_operation_log.h
// (API_OPERATION_LOG's constructor and Contains) and API_TASK_SCHEDULER::TaskActivity do not
// exist at the pin, so they are not reachable here (port/findings/include-api-pure-p001-port.md).
// What the pinned headers define and this adapter compares:
//
// - PLUGIN_ACTION_SCOPE (plugin_action_scope.h): each enumerator's underlying value, and for an
//   arbitrary int the value static_cast to the enumeration and back, with its equality to every
//   enumerator (an enum class with the implicit int underlying type holds every int), the
//   built-in relational, equality and three-way operators on two such values (they compare the
//   underlying ints), and the order std::sort and std::set give a list of them;
// - API_TASK_SCHEDULER::MAX_FINISHED_TASKS (api_task_scheduler.h);
// - the defaulted virtual destructors ~API_TASK (api_task_scheduler.h) and ~SERIALIZABLE
//   (serializable.h): ORACLE_TASK and ORACLE_SERIALIZABLE, subclasses defined here with one
//   recording member, are owned through std::shared_ptr<API_TASK> / std::shared_ptr<SERIALIZABLE>
//   or a raw base pointer that is deleted, and API_TASK::Run is called through API_TASK&. The
//   reply is the event log: run, the derived destructor body, then its member.
//
// API_TASK has no out-of-line virtual, so its vtable is emitted here. SERIALIZABLE's key function
// (Serialize) is in common/api/serializable.cpp, compiled unchanged into the audited
// serializable-reference archive for the vtable and typeinfo the inline constructor installs;
// ORACLE_SERIALIZABLE overrides Serialize and Deserialize, so no serializable.cpp body runs.
// The protobuf Any and TaskStatusResponse stay incomplete, as in the headers: FillStatus,
// Serialize and Deserialize are never called. A call through an empty slot (a null API_TASK*)
// is undefined and refused with "undefined task operation". rust/kicad-api-shim mirrors this
// file's validation order and messages.
#include "registry.h"
#include <algorithm>
#include <api/api_task_scheduler.h>
#include <api/plugin_action_scope.h>
#include <api/serializable.h>
#include <climits>
#include <compare>
#include <cstddef>
#include <cstdint>
#include <initializer_list>
#include <memory>
#include <set>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>

static_assert( std::is_same_v<std::underlying_type_t<PLUGIN_ACTION_SCOPE>, int>,
               "PLUGIN_ACTION_SCOPE is modelled on the implicit int underlying type" );
static_assert( std::has_virtual_destructor_v<API_TASK> );
static_assert( std::has_virtual_destructor_v<SERIALIZABLE> );

namespace
{
using oracle::JSON;
constexpr const char* API_UNIT = "include.api.application.pure.p001";
constexpr const char* UNDEFINED = "undefined task operation";
constexpr size_t      MAX_STEPS = 64;
constexpr size_t      MAX_SLOTS = 64;
constexpr int         MAX_TAG = 999;
constexpr size_t      MAX_VALUES = 64;

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


/// An object with exactly the given fields.
void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    if( aValue.size() != aFields.size() )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }
}


std::string Text( const JSON& aValue, const char* aField )
{
    if( !aValue.contains( aField ) || !aValue.at( aField ).is_string() )
        Fail( std::string( "expected string: " ) + aField );

    return aValue.at( aField ).get<std::string>();
}


const std::pair<const char*, PLUGIN_ACTION_SCOPE> SCOPES[] = {
    { "INVALID", PLUGIN_ACTION_SCOPE::INVALID },
    { "PCB", PLUGIN_ACTION_SCOPE::PCB },
    { "SCHEMATIC", PLUGIN_ACTION_SCOPE::SCHEMATIC },
    { "FOOTPRINT", PLUGIN_ACTION_SCOPE::FOOTPRINT },
    { "SYMBOL", PLUGIN_ACTION_SCOPE::SYMBOL },
    { "PROJECT_MANAGER", PLUGIN_ACTION_SCOPE::PROJECT_MANAGER },
    { "FOOTPRINT_WIZARD", PLUGIN_ACTION_SCOPE::FOOTPRINT_WIZARD },
};


using EVENTS = std::vector<std::string>;


/// Records its own destruction after the owning object's destructor body.
struct MEMBER
{
    MEMBER( EVENTS& aEvents, int aTag ) : m_events( aEvents ), m_tag( aTag ) {}
    ~MEMBER() { m_events.push_back( "member:" + std::to_string( m_tag ) ); }

    EVENTS& m_events;
    int     m_tag;
};


class ORACLE_TASK : public API_TASK
{
public:
    ORACLE_TASK( EVENTS& aEvents, int aTag ) :
            m_events( aEvents ), m_tag( aTag ), m_member( aEvents, aTag )
    {}

    ~ORACLE_TASK() override { m_events.push_back( "destroy:" + std::to_string( m_tag ) ); }

    void Run() override { m_events.push_back( "run:" + std::to_string( m_tag ) ); }

    void FillStatus( kiapi::common::tasks::TaskStatusResponse& ) const override
    {
        throw std::logic_error( "FillStatus is not reachable" );
    }

private:
    EVENTS& m_events;
    int     m_tag;
    MEMBER  m_member;
};


class ORACLE_SERIALIZABLE : public SERIALIZABLE
{
public:
    ORACLE_SERIALIZABLE( EVENTS& aEvents, int aTag ) :
            m_events( aEvents ), m_tag( aTag ), m_member( aEvents, aTag )
    {}

    ~ORACLE_SERIALIZABLE() override
    {
        m_events.push_back( "destroy:" + std::to_string( m_tag ) );
    }

    void Serialize( google::protobuf::Any& ) const override
    {
        throw std::logic_error( "Serialize is not reachable" );
    }

    bool Deserialize( const google::protobuf::Any& ) override
    {
        throw std::logic_error( "Deserialize is not reachable" );
    }

private:
    EVENTS& m_events;
    int     m_tag;
    MEMBER  m_member;
};


enum class STEP_KIND
{
    MAKE_SHARED,
    MAKE_RAW,
    COPY,
    RUN,
    RELEASE
};


struct STEP
{
    STEP_KIND kind;
    int       value; ///< the tag of a make step, else the slot
};


/// Decode a lifetime script; the base's run step exists only for API_TASK.
std::vector<STEP> Steps( const JSON& aScript, bool aCanRun )
{
    if( !aScript.is_array() || aScript.size() > MAX_STEPS )
        Fail( "expected script" );

    std::vector<STEP> steps;
    std::vector<bool> raw; // per slot, whether it holds a raw pointer

    for( const JSON& item : aScript )
    {
        if( !item.is_object() )
            Fail( "expected object" );

        const std::string step = Text( item, "step" );

        if( step == "make" )
        {
            Keys( item, { "step", "tag", "owner" } );
            const int         tag = oracle::Integer( item, "tag", 0, MAX_TAG );
            const std::string owner = Text( item, "owner" );

            if( owner != "shared" && owner != "raw" )
                Fail( "unknown owner" );

            if( raw.size() >= MAX_SLOTS )
                Fail( "too many slots" );

            raw.push_back( owner == "raw" );
            steps.push_back( { owner == "raw" ? STEP_KIND::MAKE_RAW : STEP_KIND::MAKE_SHARED, tag } );
            continue;
        }

        if( step != "copy" && step != "run" && step != "release" )
            Fail( "unknown step" );

        if( step == "run" && !aCanRun )
            Fail( "unknown step" );

        Keys( item, { "step", "slot" } );
        const int slot = oracle::Integer( item, "slot", 0, static_cast<int>( MAX_SLOTS ) - 1 );

        if( static_cast<size_t>( slot ) >= raw.size() )
            Fail( "unknown slot" );

        if( step == "copy" )
        {
            // Copying a raw owner would delete one object twice: a harness limit.
            if( raw[slot] )
                Fail( "raw slots cannot be copied" );

            if( raw.size() >= MAX_SLOTS )
                Fail( "too many slots" );

            raw.push_back( false );
            steps.push_back( { STEP_KIND::COPY, slot } );
        }
        else
        {
            steps.push_back( { step == "run" ? STEP_KIND::RUN : STEP_KIND::RELEASE, slot } );
        }
    }

    return steps;
}


/// One owner of a BASE object: a std::shared_ptr, or a raw pointer deleted through BASE*.
template <typename BASE>
struct SLOT
{
    std::shared_ptr<BASE> shared;
    BASE*                 raw = nullptr;
    bool                  isRaw = false;

    BASE* Get() const { return isRaw ? raw : shared.get(); }

    void Release()
    {
        if( isRaw )
        {
            // delete of a null pointer is defined and does nothing.
            delete raw;
            raw = nullptr;
        }
        else
        {
            shared.reset();
        }
    }
};


/// Refuse a script that calls through an empty slot before anything is constructed, so the
/// undefined call is never made.
void CheckDefined( const std::vector<STEP>& aSteps )
{
    std::vector<bool> live;

    for( const STEP& step : aSteps )
    {
        switch( step.kind )
        {
        case STEP_KIND::MAKE_SHARED:
        case STEP_KIND::MAKE_RAW: live.push_back( true ); break;
        case STEP_KIND::COPY: live.push_back( live[step.value] ); break;
        case STEP_KIND::RUN:
            if( !live[step.value] )
                Fail( UNDEFINED );

            break;
        case STEP_KIND::RELEASE: live[step.value] = false; break;
        }
    }
}


template <typename BASE, typename DERIVED>
JSON Lifetime( const std::vector<STEP>& aSteps )
{
    CheckDefined( aSteps );
    EVENTS                   events;
    std::vector<SLOT<BASE>> slots;

    for( const STEP& step : aSteps )
    {
        switch( step.kind )
        {
        case STEP_KIND::MAKE_SHARED:
        {
            SLOT<BASE> slot;
            slot.shared = std::shared_ptr<BASE>( new DERIVED( events, step.value ) );
            slots.push_back( std::move( slot ) );
            break;
        }
        case STEP_KIND::MAKE_RAW:
        {
            SLOT<BASE> slot;
            slot.isRaw = true;
            slot.raw = new DERIVED( events, step.value );
            slots.push_back( std::move( slot ) );
            break;
        }
        case STEP_KIND::COPY:
        {
            SLOT<BASE> slot;
            slot.shared = slots[step.value].shared;
            slots.push_back( std::move( slot ) );
            break;
        }
        case STEP_KIND::RUN:
            if constexpr( std::is_same_v<BASE, API_TASK> )
            {
                API_TASK& task = *slots[step.value].Get();
                task.Run();
            }

            break;
        case STEP_KIND::RELEASE: slots[step.value].Release(); break;
        }
    }

    // The remaining owners are released in slot order, as the Rust shim releases them.
    for( SLOT<BASE>& slot : slots )
        slot.Release();

    return JSON{ { "events", events } };
}


JSON run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "plugin_action_scope_enumerators" )
    {
        Keys( aInput, { "op" } );
        JSON enumerators = JSON::array();

        for( const auto& [name, scope] : SCOPES )
            enumerators.push_back( JSON::array( { name, static_cast<int>( scope ) } ) );

        return JSON{ { "enumerators", enumerators } };
    }

    if( op == "plugin_action_scope" )
    {
        Keys( aInput, { "op", "value" } );
        const int                 value = oracle::Integer( aInput, "value", INT_MIN, INT_MAX );
        const PLUGIN_ACTION_SCOPE scope = static_cast<PLUGIN_ACTION_SCOPE>( value );
        JSON                      equals = JSON::array();

        for( const auto& [name, enumerator] : SCOPES )
            equals.push_back( scope == enumerator );

        return JSON{ { "underlying", static_cast<int>( scope ) }, { "equals", equals } };
    }

    if( op == "plugin_action_scope_compare" )
    {
        Keys( aInput, { "op", "left", "right" } );
        const PLUGIN_ACTION_SCOPE left = static_cast<PLUGIN_ACTION_SCOPE>(
                oracle::Integer( aInput, "left", INT_MIN, INT_MAX ) );
        const PLUGIN_ACTION_SCOPE right = static_cast<PLUGIN_ACTION_SCOPE>(
                oracle::Integer( aInput, "right", INT_MIN, INT_MAX ) );
        const std::strong_ordering order = left <=> right;
        const int threeWay = order < 0 ? -1 : ( order > 0 ? 1 : 0 );

        return JSON{ { "lt", left < right },  { "le", left <= right }, { "gt", left > right },
                     { "ge", left >= right }, { "eq", left == right }, { "ne", left != right },
                     { "three_way", threeWay } };
    }

    if( op == "plugin_action_scope_sort" )
    {
        Keys( aInput, { "op", "values" } );
        const JSON& values = aInput.at( "values" );

        if( !values.is_array() || values.size() > MAX_VALUES )
            Fail( "expected values" );

        std::vector<PLUGIN_ACTION_SCOPE> scopes;

        for( const JSON& item : values )
        {
            const JSON element = JSON::object( { { "values", item } } );
            scopes.push_back( static_cast<PLUGIN_ACTION_SCOPE>(
                    oracle::Integer( element, "values", INT_MIN, INT_MAX ) ) );
        }

        const std::set<PLUGIN_ACTION_SCOPE> set( scopes.begin(), scopes.end() );
        std::sort( scopes.begin(), scopes.end() );
        JSON sorted = JSON::array();
        JSON ordered = JSON::array();

        for( PLUGIN_ACTION_SCOPE scope : scopes )
            sorted.push_back( static_cast<int>( scope ) );

        for( PLUGIN_ACTION_SCOPE scope : set )
            ordered.push_back( static_cast<int>( scope ) );

        return JSON{ { "sorted", sorted }, { "set", ordered } };
    }

    if( op == "max_finished_tasks" )
    {
        Keys( aInput, { "op" } );
        return JSON{ { "value", static_cast<uint64_t>( API_TASK_SCHEDULER::MAX_FINISHED_TASKS ) } };
    }

    if( op == "lifetime" )
    {
        Keys( aInput, { "op", "base", "script" } );
        const std::string base = Text( aInput, "base" );

        if( base == "API_TASK" )
            return Lifetime<API_TASK, ORACLE_TASK>( Steps( aInput.at( "script" ), true ) );

        if( base == "SERIALIZABLE" )
        {
            return Lifetime<SERIALIZABLE, ORACLE_SERIALIZABLE>(
                    Steps( aInput.at( "script" ), false ) );
        }

        Fail( "unknown base" );
    }

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludeApiP001( REGISTRY& aRegistry )
{
    aRegistry.Add( API_UNIT, "include/api/*.h", run );
}
} // namespace oracle

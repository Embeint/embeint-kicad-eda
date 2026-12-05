// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned tool_manager.h, tool_menu.h, tools_holder.h and zoom_menu.h bodies.
// All class renamings, foreign member fixtures and unavailable-call boundaries are
// adapter-local. No native public constructor or backend is replaced. *_probe
// requests are a separate diagnostic corpus, never production oracle successes.
// Private access uses explicit-instantiation member pointers, without editing the pin.
#include "tool_framework_names.h"

#include "registry.h"
#include <wx/window.h>
#include <tool/tool_manager.h>
#include <tool/action_manager.h>
#include <tool/tools_holder.h>
// Foreign tool reference fixture: GetSubMenus never calls or reads it.
class TOOL_INTERACTIVE
{
};
#include <tool/tool_menu.h>
#include <tool/zoom_menu.h>
#include <array>
#include <bit>
#include <climits>
#include <cstring>
#include <memory>
#include <new>
#include <type_traits>
#include <unistd.h>
#include <sys/wait.h>

namespace tool_p005
{
using oracle::JSON;
constexpr auto UNIT = "include.tool.application.ui.p005";
constexpr auto OWNER = "common.tool.application.ui.p008";
struct CONTEXT
{
    JSON                 events = JSON::array();
    bool                 diagnostic = false, answer = false, fail = false, copyFail = false, moveFail = false;
    bool                 allocFail = false, fixtureConstruction = false, pushFail = false, popFail = false;
    bool                 zoomAlloc = false, conversionFail = false;
    JSON                 eventData;
    int                  counter = 0;
    std::map<void*, int> allocations;
    int                  terminatePipe = -1;
};
// Native harness state only. Each request arms a stack-owned context and restores
// the previous pointer; no portable implementation state is process-global.
thread_local CONTEXT* context = nullptr;
struct ARM
{
    CONTEXT* prior;
    ARM( CONTEXT& aContext ) :
            prior( context )
    {
        context = &aContext;
    }
    ~ARM() { context = prior; }
};
// Only these explicitly thrown adapter-local boundaries are observations. Other
// oracle UNPORTEDs/exceptions remain reference failures. This follows the accepted
// include_settings_p001 header-prefix pattern; it never reports a native success.
struct REFERENCE_BOUNDARY : oracle::UNPORTED
{
    JSON arguments;
    JSON prefixEvents;
    JSON instrumentationUnwind = JSON::array();
    bool constructorOnly;
    REFERENCE_BOUNDARY( std::string symbol, std::string owner, JSON args, bool noPrefix = false ) :
            oracle::UNPORTED( std::move( symbol ), std::move( owner ) ),
            arguments( std::move( args ) ),
            prefixEvents( context ? context->events : JSON::array() ),
            constructorOnly( noPrefix )
    {
    }
    void CaptureUnwind( const CONTEXT& ctx )
    {
        for( size_t i = prefixEvents.size(); i < ctx.events.size(); ++i )
            instrumentationUnwind.push_back( ctx.events[i] );
    }
    JSON Observation() const
    {
        return { { "qualification", "unavailable dependency boundary" },
                 { "reference_scope", constructorOnly ? "no constructor qualification" : "owned header prefix only" },
                 { "deferred",
                   { { "unit", unit },
                     { "upstream", upstream },
                     { "args", arguments },
                     { "prefix_events", prefixEvents },
                     { "instrumentation_unwind_events", instrumentationUnwind } } } };
    }
};
struct THROWN : std::exception
{
    const char* kind;
    explicit THROWN( const char* aKind ) :
            kind( aKind )
    {
    }
    const char* what() const noexcept override { return kind; }
};
[[noreturn]] void Fail( const std::string& message )
{
    throw std::invalid_argument( message );
}
void Keys( const JSON& v, std::initializer_list<const char*> keys )
{
    if( !v.is_object() )
        Fail( "expected object" );
    if( v.size() != keys.size() )
        Fail( "unexpected or missing field" );
    for( auto k : keys )
        if( !v.contains( k ) )
            Fail( "unexpected or missing field" );
}
std::string Text( const JSON& v, const char* key )
{
    const auto& s = v.at( key );
    if( !s.is_string() || s.get_ref<const std::string&>().size() > 128 )
        Fail( std::string( "expected string: " ) + key );
    return s.get<std::string>();
}
int Int( const JSON& v, const char* key )
{
    return oracle::Integer( JSON{ { key, v } }, key, INT_MIN, INT_MAX );
}
int Pointer( const JSON& v )
{
    int n = Int( v, "pointer" );
    if( n < 0 || n > 64 )
        Fail( "integer out of range: pointer" );
    return n;
}
bool Bool( const JSON& v )
{
    if( !v.is_boolean() )
        Fail( "expected bool" );
    return v.get<bool>();
}
const JSON& List( const JSON& v )
{
    if( !v.is_array() || v.size() > 64 )
        Fail( "expected bounded array" );
    return v;
}
uint64_t Bits( const JSON& v )
{
    if( !v.is_string() || v.get_ref<const std::string&>().size() != 16 )
        Fail( "expected binary64 bits" );
    uint64_t n = 0;
    for( char c : v.get_ref<const std::string&>() )
    {
        int x = c >= '0' && c <= '9'   ? c - '0'
                : c >= 'a' && c <= 'f' ? c - 'a' + 10
                : c >= 'A' && c <= 'F' ? c - 'A' + 10
                                       : -1;
        if( x < 0 )
            Fail( "expected binary64 bits" );
        n = n * 16 + x;
    }
    return n;
}
std::string Hex( double v )
{
    const char* chars = "0123456789abcdef";
    auto        bits = std::bit_cast<uint64_t>( v );
    std::string s( 16, '0' );
    for( int i = 15; i >= 0; --i )
    {
        s[i] = chars[bits & 15];
        bits >>= 4;
    }
    return s;
}
template <typename T>
T* Ptr( int n )
{
    return reinterpret_cast<T*>( static_cast<uintptr_t>( n ) );
}
template <typename T>
int Id( T* p )
{
    return static_cast<int>( reinterpret_cast<uintptr_t>( p ) );
}
JSON Error( const oracle::UNPORTED& e )
{
    return { { "kind", "unported" }, { "upstream", e.upstream }, { "unit", e.unit } };
}
JSON Error( const THROWN& e )
{
    return { { "kind", "thrown" }, { "message", e.kind } };
}
struct PROBE
{
    int      value;
    CONTEXT* log;
    explicit PROBE( int v ) :
            value( v ),
            log( context )
    {
        log->events.push_back( { "construct", value } );
    }
    PROBE( const PROBE& p ) :
            value( p.value ),
            log( p.log )
    {
        log->events.push_back( { "copy", value } );
        if( log->copyFail )
            throw THROWN( "copy" );
    }
    PROBE( PROBE&& p ) :
            value( p.value ),
            log( p.log )
    {
        log->events.push_back( { "move", value } );
        if( log->moveFail )
            throw THROWN( "move" );
        p.value = -1;
    }
    ~PROBE() { log->events.push_back( { "destroy", value } ); }
    static void* operator new( std::size_t n )
    {
        if( context->allocFail )
            throw std::bad_alloc();
        return ::operator new( n );
    }
    static void operator delete( void* p ) noexcept { ::operator delete( p ); }
};
struct EVENT_PAYLOAD
{
    CONTEXT* log;
    int      value;
    EVENT_PAYLOAD() :
            log( context ),
            value( context->eventData.at( "parameter" ).get<int>() )
    {
    }
    EVENT_PAYLOAD( const EVENT_PAYLOAD& p ) :
            log( p.log ),
            value( p.value )
    {
        log->events.push_back( { "copy_event", log->eventData } );
        if( log->copyFail )
            throw THROWN( "event-copy" );
    }
    EVENT_PAYLOAD( EVENT_PAYLOAD&& p ) :
            log( p.log ),
            value( p.value )
    {
    }
    ~EVENT_PAYLOAD() { log->events.push_back( { "destroy_event", log->eventData } ); }
};
template <class Tag, typename Tag::type member>
struct ACCESS
{
    friend typename Tag::type Get( Tag ) { return member; }
};
#define ACCESS_TYPE( TAG, CLASS, TYPE, MEMBER )                                                                        \
    struct TAG                                                                                                         \
    {                                                                                                                  \
        using type = TYPE;                                                                                             \
        friend type Get( TAG );                                                                                        \
    };                                                                                                                 \
    template struct ACCESS<TAG, &CLASS::MEMBER>;
#define ACCESS_MEMBER( TAG, CLASS, TYPE, MEMBER ) ACCESS_TYPE( TAG, CLASS, TYPE CLASS::*, MEMBER )
using INDEX = TOOL_MANAGER::ID_STATE_MAP;
using TYPES = std::map<const char*, TOOL_BASE*>;
ACCESS_MEMBER( Order, TOOL_MANAGER, std::vector<TOOL_BASE*>, m_toolOrder )
ACCESS_MEMBER( Registered, TOOL_MANAGER, TOOL_MANAGER::TOOL_STATE_MAP, m_toolState )
ACCESS_MEMBER( Index, TOOL_MANAGER, INDEX, m_toolIdIndex )
ACCESS_MEMBER( Types, TOOL_MANAGER, TYPES, m_toolTypes )
ACCESS_MEMBER( Active, TOOL_MANAGER, TOOL_MANAGER::ID_LIST, m_activeTools )
ACCESS_MEMBER( ActionMgr, TOOL_MANAGER, ACTION_MANAGER*, m_actionMgr )
ACCESS_MEMBER( Model, TOOL_MANAGER, EDA_ITEM*, m_model )
ACCESS_MEMBER( View, TOOL_MANAGER, KIGFX::VIEW*, m_view )
ACCESS_MEMBER( Controls, TOOL_MANAGER, KIGFX::VIEW_CONTROLS*, m_viewControls )
ACCESS_MEMBER( Holder, TOOL_MANAGER, TOOLS_HOLDER*, m_frame )
ACCESS_MEMBER( Settings, TOOL_MANAGER, APP_SETTINGS_BASE*, m_settings )
ACCESS_MEMBER( Cursor, TOOL_MANAGER, VECTOR2D, m_menuCursor )
ACCESS_MEMBER( MenuActive, TOOL_MANAGER, bool, m_menuActive )
ACCESS_MEMBER( Warp, TOOL_MANAGER, bool, m_warpMouseAfterContextMenu )
using REGISTERED = bool ( TOOL_MANAGER::* )( TOOL_BASE* ) const;
ACCESS_TYPE( IsRegistered, TOOL_MANAGER, REGISTERED, isRegistered )
using CREATE = ACTION_MENU* (ZOOM_MENU::*) () const;
ACCESS_TYPE( Create, ZOOM_MENU, CREATE, create )
// Event fixtures initialise the genuine header's entire object via its inline
// constructor and adapter-local init boundary; every copied scalar is defined.
ACCESS_MEMBER( EventParam, TOOL_EVENT, ki::any, m_param )
ACCESS_MEMBER( EventPass, TOOL_EVENT, bool, m_passEvent )
ACCESS_MEMBER( EventPosition, TOOL_EVENT, bool, m_hasPosition )
ACCESS_MEMBER( EventForce, TOOL_EVENT, bool, m_forceImmediate )
ACCESS_MEMBER( EventReactivate, TOOL_EVENT, bool, m_reactivate )
ACCESS_MEMBER( EventCommand, TOOL_EVENT, std::string, m_commandStr )
class TOOL_A : public TOOL_BASE
{
public:
    TOOL_A() :
            TOOL_BASE( BATCH, 1 )
    {
    }
    void Reset( RESET_REASON ) override {}
};
class OTHER_BASE
{
public:
    virtual ~OTHER_BASE() = default;
};
// The TOOL_BASE subobject is secondary, so the genuine static downcast must
// adjust the pointer. No reinterpret cast stands in for that header body.
class TOOL_B : public OTHER_BASE, public TOOL_BASE
{
public:
    TOOL_B() :
            TOOL_BASE( BATCH, 2 )
    {
    }
    void Reset( RESET_REASON ) override {}
};
class ACTION_FIXTURE : public TOOL_ACTION
{
public:
    ACTION_FIXTURE() :
            TOOL_ACTION()
    {
    }
};
struct TOOL_OBJECTS
{
    std::array<TOOL_A, 32> a;
    std::array<TOOL_B, 32> b;
    TOOL_BASE*             Pointer( int n )
    {
        return n == 0  ? nullptr
               : n % 2 ? static_cast<TOOL_BASE*>( &a[( n - 1 ) / 2] )
                       : static_cast<TOOL_BASE*>( &b[( n - 1 ) / 2] );
    }
    int Id( TOOL_BASE* p )
    {
        for( int i = 0; i <= 64; ++i )
            if( Pointer( i ) == p )
                return i;
        throw std::logic_error( "unknown tool identity" );
    }
    template <typename T>
    int DerivedId( T* p )
    {
        int id = Id( p );
        return p && static_cast<void*>( p ) != static_cast<void*>( static_cast<TOOL_BASE*>( p ) ) ? id + 64 : id;
    }
};
JSON Environment( TOOL_MANAGER& m )
{
    return { Id( m.GetActionManager() ), Id( m.GetModel() ),      Id( m.GetView() ),
             Id( m.GetViewControls() ),  Id( m.GetToolHolder() ), Id( m.GetSettings() ) };
}
JSON ManagerFixture( const JSON& v )
{
    Keys( v, { "op", "state", "steps" } );
    const auto& s = v.at( "state" );
    Keys( s, { "order", "registered", "id_index", "types", "active", "environment", "cursor", "menu_active", "warp" } );
    TOOL_OBJECTS tools;
    TOOL_MANAGER m;
    for( const auto& p : List( s.at( "order" ) ) )
        ( m.*Get( Order{} ) ).push_back( tools.Pointer( Pointer( p ) ) );
    for( const auto& p : List( s.at( "registered" ) ) )
        if( !( m.*Get( Registered{} ) ).emplace( tools.Pointer( Pointer( p ) ), nullptr ).second )
            Fail( "invalid fixture: duplicate map keys" );
    for( const auto& p : List( s.at( "id_index" ) ) )
    {
        List( p );
        if( p.size() != 2 )
            Fail( "wrong fixture tuple length" );
        using STATE = INDEX::mapped_type;
        auto state = reinterpret_cast<STATE>( static_cast<uintptr_t>( Pointer( p[1] ) ) );
        if( !( m.*Get( Index{} ) ).emplace( Int( p[0], "id" ), state ).second )
            Fail( "invalid fixture: duplicate map keys" );
    }
    static const std::string copiedName = typeid( TOOL_A ).name();
    for( const auto& p : List( s.at( "types" ) ) )
    {
        List( p );
        if( p.size() != 2 )
            Fail( "wrong fixture tuple length" );
        int key = Int( p[0], "type key" );
        if( key < 1 || key > 3 )
            Fail( "integer out of range: type key" );
        const char* name = key == 1 ? typeid( TOOL_A ).name() : key == 2 ? typeid( TOOL_B ).name() : copiedName.c_str();
        if( !( m.*Get( Types{} ) ).emplace( name, tools.Pointer( Pointer( p[1] ) ) ).second )
            Fail( "invalid fixture: duplicate map keys" );
    }
    for( const auto& p : List( s.at( "active" ) ) )
        ( m.*Get( Active{} ) ).push_back( Int( p, "id" ) );
    const auto& e = List( s.at( "environment" ) );
    const auto& c = List( s.at( "cursor" ) );
    if( e.size() != 6 || c.size() != 2 )
        Fail( "wrong fixture tuple length" );
    m.*Get( ActionMgr{} ) = Ptr<ACTION_MANAGER>( Pointer( e[0] ) );
    m.*Get( Model{} ) = Ptr<EDA_ITEM>( Pointer( e[1] ) );
    m.*Get( View{} ) = Ptr<KIGFX::VIEW>( Pointer( e[2] ) );
    m.*Get( Controls{} ) = Ptr<KIGFX::VIEW_CONTROLS>( Pointer( e[3] ) );
    m.*Get( Holder{} ) = Ptr<TOOLS_HOLDER>( Pointer( e[4] ) );
    m.*Get( Settings{} ) = Ptr<APP_SETTINGS_BASE>( Pointer( e[5] ) );
    m.*Get( Cursor{} ) = VECTOR2D( std::bit_cast<double>( Bits( c[0] ) ), std::bit_cast<double>( Bits( c[1] ) ) );
    m.*Get( MenuActive{} ) = Bool( s.at( "menu_active" ) );
    m.*Get( Warp{} ) = Bool( s.at( "warp" ) );
    JSON results = JSON::array();
    for( const auto& step : List( v.at( "steps" ) ) )
    {
        auto op = Text( step, "op" );
        if( op == "environment" )
        {
            Keys( step, { "op" } );
            results.push_back( Environment( m ) );
        }
        else if( op == "clear_model" )
        {
            Keys( step, { "op" } );
            m.ClearModel();
            results.push_back( nullptr );
        }
        else if( op == "current_id" )
        {
            Keys( step, { "op" } );
            results.push_back( m.GetCurrentToolId() );
        }
        else if( op == "current_state" )
        {
            Keys( step, { "op" } );
            results.push_back( Id( m.GetCurrentToolState() ) );
        }
        else if( op == "current_tool" )
        {
            Keys( step, { "op" } );
            results.push_back( tools.Id( m.GetCurrentTool() ) );
        }
        else if( op == "tools" || op == "mutate_copy" )
        {
            Keys( step, { "op" } );
            auto copy = m.Tools();
            if( op == "mutate_copy" )
                copy.clear();
            JSON out = JSON::array();
            for( auto p : m.Tools() )
                out.push_back( tools.Id( p ) );
            results.push_back( out );
        }
        else if( op == "registered" )
        {
            Keys( step, { "op", "pointer" } );
            results.push_back( ( m.*Get( IsRegistered{} ) )( tools.Pointer( Pointer( step.at( "pointer" ) ) ) ) );
        }
        else if( op == "get_tool" )
        {
            Keys( step, { "op", "key" } );
            int key = Int( step.at( "key" ), "type key" );
            if( key < 1 || key > 2 )
                Fail( "integer out of range: type key" );
            auto it = ( m.*Get( Types{} ) ).find( key == 1 ? typeid( TOOL_A ).name() : typeid( TOOL_B ).name() );
            int  id = it == ( m.*Get( Types{} ) ).end() ? 0 : tools.Id( it->second );
            if( id && ( ( key == 1 && id % 2 == 0 ) || ( key == 2 && id % 2 == 1 ) ) )
                Fail( "undefined: invalid TOOL_BASE static downcast" );
            results.push_back( key == 1 ? tools.DerivedId( m.GetTool<TOOL_A>() )
                                        : tools.DerivedId( m.GetTool<TOOL_B>() ) );
        }
        else if( op == "menu" )
        {
            Keys( step, { "op" } );
            auto c = m.GetMenuCursorPos();
            results.push_back( { m.IsContextMenuActive(), Hex( c.x ), Hex( c.y ) } );
        }
        else if( op == "veto" )
        {
            Keys( step, { "op" } );
            m.VetoContextMenuMouseWarp();
            results.push_back( nullptr );
        }
        else
            Fail( "unknown step" );
    }
    return { { "qualification", "state fixture" },
             { "results", results },
             { "environment", Environment( m ) },
             { "warp", m.*Get( Warp{} ) } };
}
class HOLDER : public TOOLS_HOLDER
{
public:
    wxWindow* GetToolCanvas() const override { throw std::logic_error( "unreachable fixture canvas" ); }
    void      Configure( const JSON& v )
    {
        m_toolManager = Ptr<TOOL_MANAGER>( Pointer( v.at( "manager" ) ) );
        m_toolDispatcher = Ptr<TOOL_DISPATCHER>( Pointer( v.at( "dispatcher" ) ) );
        m_dummySelection.SetIsHover( Bool( v.at( "hover" ) ) );
        for( const auto& s : List( v.at( "stack" ) ) )
        {
            if( !s.is_string() || s.get_ref<const std::string&>().size() > 128 )
                Fail( "expected string" );
            m_toolStack.push_back( s.get<std::string>() );
        }
        m_immediateActions = Bool( v.at( "immediate" ) );
        m_dragAction = static_cast<MOUSE_DRAG_ACTION>( Int( v.at( "drag" ), "drag" ) );
        m_moveWarpsCursor = Bool( v.at( "warp" ) );
    }
};
JSON HolderFixture( const JSON& v )
{
    Keys( v, { "op", "manager", "dispatcher", "hover", "stack", "immediate", "drag", "warp", "steps" } );
    HOLDER h;
    h.Configure( v );
    JSON results = JSON::array();
    for( const auto& s : List( v.at( "steps" ) ) )
    {
        auto op = Text( s, "op" );
        if( op == "get" )
        {
            Keys( s, { "op" } );
            results.push_back( { Id( h.GetToolManager() ), Id( h.GetToolDispatcher() ),
                                 h.GetCurrentSelection().IsHover(), h.ToolStackIsEmpty(), h.GetDoImmediateActions(),
                                 static_cast<int>( h.GetDragAction() ), h.GetMoveWarpsCursor() } );
        }
        else if( op == "selection" )
        {
            Keys( s, { "op", "hover" } );
            h.GetCurrentSelection().SetIsHover( Bool( s.at( "hover" ) ) );
        }
        else if( op == "defaults" )
        {
            Keys( s, { "op" } );
            ACTION_CONDITIONS conditions;
            h.RegisterUIUpdateHandler( 17, conditions );
            h.UnregisterUIUpdateHandler( -1 );
            h.DisplayToolMsg( wxEmptyString );
            // Empty native default virtuals never inspect these arguments. Forming
            // a reference to a non-object would nevertheless be UB, so use a real
            // header action fixture below, not an invented non-null reference.
            ACTION_FIXTURE action;
            h.SelectToolbarAction( action );
            h.RefreshCanvas();
            if( !h.ConfigBaseName().empty() )
                throw std::logic_error( "nonempty default config name" );
            results.push_back( JSON::array() );
        }
        else
            Fail( "unknown step" );
    }
    return { { "qualification", "state fixture" }, { "results", results } };
}
template <typename T>
JSON ParameterCall( TOOL_MANAGER& m, const std::string& call, COMMIT* commit, T parameter )
{
    ACTION_FIXTURE action;
    if( call == "run_name" )
        return m.RunAction( "fixture.action", parameter );
    if( call == "post_name" )
        return m.PostAction( "fixture.action", parameter );
    if constexpr( !std::is_convertible_v<T, COMMIT*> )
    {
        if( call == "run_action" )
            return m.RunAction( action, parameter );
        if( call == "post_action" )
            return m.PostAction( action, parameter );
    }
    if( call == "sync" )
        return m.RunSynchronousAction( action, commit, parameter );
    Fail( "undefined: unsupported parameterized call" );
}
// Pass through without an extra by-value forwarding helper for lifecycle probes.
#define PROBE_CALL( ARG )                                                                                              \
    if( call == "run_name" )                                                                                           \
        result = m.RunAction( "fixture.action", ARG );                                                                 \
    else if( call == "post_name" )                                                                                     \
        result = m.PostAction( "fixture.action", ARG );                                                                \
    else if( call == "run_action" )                                                                                    \
        result = m.RunAction( action, ARG );                                                                           \
    else if( call == "post_action" )                                                                                   \
        result = m.PostAction( action, ARG );                                                                          \
    else if( call == "sync" )                                                                                          \
        result = m.RunSynchronousAction( action, commit, ARG );                                                        \
    else                                                                                                               \
        Fail( "undefined: unsupported parameterized call" );
JSON Actions( const JSON& v, bool diagnostic )
{
    Keys( v, { "op", "calls" } );
    CONTEXT ctx;
    ctx.diagnostic = diagnostic;
    ARM          arm( ctx );
    TOOL_MANAGER m;
    JSON         results = JSON::array();
    for( const auto& c : List( v.at( "calls" ) ) )
    {
        Keys( c, { "call", "parameter", "value", "commit", "answer", "fail", "copy_fail", "move_fail", "alloc_fail" } );
        auto call = Text( c, "call" ), parameter = Text( c, "parameter" );
        int  value = Int( c.at( "value" ), "value" );
        auto commit = Ptr<COMMIT>( Pointer( c.at( "commit" ) ) );
        ctx.answer = Bool( c.at( "answer" ) );
        ctx.fail = Bool( c.at( "fail" ) );
        ctx.copyFail = Bool( c.at( "copy_fail" ) );
        ctx.moveFail = Bool( c.at( "move_fail" ) );
        ctx.allocFail = Bool( c.at( "alloc_fail" ) );
        ctx.conversionFail = parameter == "reference_ctor_fail";
        if( call != "run_name" && call != "post_name" && call != "run_action" && call != "post_action" && call != "sync"
            && call != "api" )
            Fail( "unknown call" );
        JSON result;
        try
        {
            ACTION_FIXTURE action;
            if( parameter == "empty" )
            {
                if( call == "run_name" )
                    result = m.RunAction( "fixture.action" );
                else if( call == "post_name" )
                    result = m.PostAction( "fixture.action" );
                else if( call == "run_action" )
                    result = m.RunAction( action );
                else if( call == "post_action" )
                {
                    m.PostAction( action );
                    result = nullptr;
                }
                else if( call == "sync" )
                    result = m.RunSynchronousAction( action, commit );
                else
                    result = m.PostAPIAction( action, commit );
            }
            else if( parameter == "int" )
                result = ParameterCall( m, call, commit, value );
            else if( parameter == "commit" )
            {
                if( call == "run_action" || call == "post_action" )
                    Fail( call == "run_action" ? "ill-formed: RunAction(action,T) enable_if"
                                               : "ill-formed: PostAction(action,T) enable_if" );
                result = ParameterCall( m, call, commit, Ptr<COMMIT>( Pointer( value ) ) );
            }
            else if( parameter == "reference_commit" )
                Fail( "ill-formed: RunAction(name,T) overload set" );
            else if( parameter == "probe" )
            {
                PROBE_CALL( PROBE( value ) )
            }
            else if( parameter == "reference" || parameter == "reference_ctor_fail" )
            {
                PROBE probe( value );
                if( call == "run_name" )
                    result = m.RunAction<const PROBE&>( std::string( "fixture.action" ), probe );
                else if( call == "post_name" )
                    result = m.PostAction<const PROBE&>( "fixture.action", probe );
                else if( call == "run_action" )
                    result = m.RunAction<const PROBE&>( action, probe );
                else if( call == "post_action" )
                    result = m.PostAction<const PROBE&>( action, probe );
                else if( call == "sync" )
                    result = m.RunSynchronousAction<const PROBE&>( action, commit, probe );
                else
                    Fail( "undefined: unsupported parameterized call" );
            }
            else
                Fail( "unknown parameter" );
            results.push_back( { { "value", result } } );
        }
        catch( REFERENCE_BOUNDARY& e )
        {
            if( !diagnostic )
            {
                e.CaptureUnwind( ctx );
                throw;
            }
            results.push_back( { { "error", Error( e ) } } );
        }
        catch( const THROWN& e )
        {
            if( !diagnostic )
                throw;
            results.push_back( { { "error", Error( e ) } } );
        }
        catch( const std::bad_alloc& )
        {
            if( !diagnostic )
                throw;
            results.push_back(
                    { { "error", { { "kind", "resource" }, { "message", "ki::any external allocation" } } } } );
        }
    }
    return { { "qualification", "diagnostic dependency seam" }, { "results", results }, { "events", ctx.events } };
}
void PushBoundary( const TOOL_EVENT& event );
void PopBoundary( const TOOL_EVENT& event );
JSON EventData( const TOOL_EVENT& event )
{
    const auto& payload = ki::any_cast<const EVENT_PAYLOAD&>( event.*Get( EventParam{} ) );
    return { { "command", event.*Get( EventCommand{} ) },
             { "commit", Id( event.Commit() ) },
             { "parameter", payload.value } };
}
JSON PusherBody( const JSON& v, TOOL_EVENT& event, HOLDER& holder )
{
    bool null = Bool( v.at( "null_holder" ) ), bodyFail = Bool( v.at( "body_fail" ) ),
         nested = Bool( v.at( "nested" ) );
    try
    {
        if( null )
        {
            // A refused null dereference: first evaluate the genuine member copy,
            // including its failure precedence. Never execute a null member call.
            TOOL_EVENT copied( event );
            return { { "error",
                       { { "kind", "invalid_input" }, { "message", "undefined: null SCOPED_TOOL_PUSHER holder" } } } };
        }
        {
            SCOPED_TOOL_PUSHER push( &holder, event );
            context->events.push_back( { "body" } );
            if( nested )
            {
                SCOPED_TOOL_PUSHER inner( &holder, event );
                context->events.push_back( { "nested" } );
            }
            if( bodyFail )
                throw THROWN( "body" );
        }
        return { { "value", nullptr } };
    }
    catch( const THROWN& e )
    {
        return { { "error", Error( e ) } };
    }
    catch( REFERENCE_BOUNDARY& e )
    {
        e.CaptureUnwind( *context );
        throw;
    }
}
JSON Pusher( const JSON& v, bool diagnostic, bool unexpectedChildThrow = false )
{
    Keys( v, { "op", "event", "null_holder", "copy_fail", "push_fail", "pop_fail", "body_fail", "nested" } );
    const auto& data = v.at( "event" );
    Keys( data, { "command", "commit", "parameter" } );
    auto name = Text( data, "command" );
    int  commit = Pointer( data.at( "commit" ) );
    Int( data.at( "parameter" ), "parameter" );
    CONTEXT ctx;
    ctx.diagnostic = diagnostic;
    ctx.eventData = data;
    ctx.copyFail = Bool( v.at( "copy_fail" ) );
    ctx.pushFail = Bool( v.at( "push_fail" ) );
    ctx.popFail = Bool( v.at( "pop_fail" ) );
    Bool( v.at( "null_holder" ) );
    Bool( v.at( "body_fail" ) );
    Bool( v.at( "nested" ) );
    ARM        arm( ctx );
    TOOL_EVENT event( TC_COMMAND, TA_ACTION, name );
    event.SetCommit( Ptr<COMMIT>( commit ) );
    event.*Get( EventParam{} ) = ki::any( EVENT_PAYLOAD() );
    ctx.events = JSON::array();
    HOLDER holder;
    if( ctx.popFail && diagnostic )
    {
        // Execute the genuine noexcept destructor in a child. Its termination
        // handler records the actual last event order; no process crash is blessed.
        int fds[2];
        if( pipe( fds ) != 0 )
            throw std::runtime_error( "pusher pipe failed" );
        std::cout.flush();
        std::cerr.flush();
        std::fflush( nullptr );
        pid_t pid = fork();
        if( pid < 0 )
            throw std::runtime_error( "pusher fork failed" );
        if( pid == 0 )
        {
            close( fds[0] );
            ctx.terminatePipe = fds[1];
            std::set_terminate(
                    []()
                    {
                        JSON        result = { { "qualification", "diagnostic dependency seam" },
                                               { "outcome", { { "error", { { "kind", "terminate" } } } } },
                                               { "events", context->events } };
                        auto        bytes = result.dump();
                        const char* p = bytes.data();
                        size_t      left = bytes.size();
                        while( left )
                        {
                            auto n = write( context->terminatePipe, p, left );
                            if( n <= 0 )
                                _exit( 72 );
                            p += n;
                            left -= n;
                        }
                        _exit( 71 );
                    } );
            try
            {
                // Adapter-only actual-process regression; never a body result.
                if( unexpectedChildThrow )
                    throw std::runtime_error( "injected unexpected child exception" );
                auto result = PusherBody( v, event, holder );
                auto bytes = JSON{
                    { "qualification", "diagnostic dependency seam" }, { "outcome", result }, { "events", ctx.events }
                }.dump();
                const char* next = bytes.data();
                size_t      left = bytes.size();
                while( left )
                {
                    ssize_t written = write( fds[1], next, left );
                    if( written <= 0 )
                        _exit( 72 );
                    next += written;
                    left -= written;
                }
                _exit( 70 );
            }
            catch( const std::exception& error )
            {
                auto diagnostic = JSON{
                    { "native_child_exception", error.what() },
                    { "events", ctx.events },
                    { "nothrow_pusher", std::is_nothrow_destructible_v<SCOPED_TOOL_PUSHER> }
                }.dump();
                ssize_t written = write( fds[1], diagnostic.data(), diagnostic.size() );
                _exit( written == static_cast<ssize_t>( diagnostic.size() ) ? 73 : 72 );
            }
            catch( ... )
            {
                _exit( 74 );
            }
        }
        close( fds[1] );
        std::string bytes;
        char        buffer[4096];
        ssize_t     count;
        while( ( count = read( fds[0], buffer, sizeof( buffer ) ) ) > 0 )
            bytes.append( buffer, count );
        close( fds[0] );
        int status = 0;
        if( waitpid( pid, &status, 0 ) != pid || !WIFEXITED( status )
            || ( WEXITSTATUS( status ) != 70 && WEXITSTATUS( status ) != 71 ) )
            throw std::runtime_error( "pusher child failed: " + bytes );
        return JSON::parse( bytes );
    }
    auto result = PusherBody( v, event, holder );
    if( !diagnostic )
    {
        if( result.contains( "error" ) )
        {
            const auto& e = result.at( "error" );
            if( e.at( "kind" ) == "unported" )
                throw oracle::UNPORTED( e.at( "upstream" ), e.at( "unit" ) );
            if( e.at( "kind" ) == "invalid_input" )
                Fail( e.at( "message" ) );
            throw std::runtime_error( "unexpected pusher fixture exception" );
        }
        return nullptr;
    }
    return { { "qualification", "diagnostic dependency seam" }, { "outcome", result }, { "events", ctx.events } };
}
JSON Zoom( const JSON& v, bool diagnostic )
{
    Keys( v, { "op", "parent", "allocation_fail" } );
    int     parent = Pointer( v.at( "parent" ) );
    CONTEXT ctx;
    ctx.diagnostic = diagnostic;
    ctx.allocFail = Bool( v.at( "allocation_fail" ) );
    ARM arm( ctx );
    ctx.fixtureConstruction = true;
    ZOOM_MENU original( Ptr<EDA_DRAW_FRAME>( parent ) );
    ctx.fixtureConstruction = false;
    ctx.zoomAlloc = true;
    JSON results = JSON::array();
    for( int i = 0; i < ( diagnostic ? 2 : 1 ); ++i )
    {
        try
        {
            auto* created = ( original.*Get( Create{} ) )();
            results.push_back( { { "value", ctx.allocations.at( created ) } } );
            delete created;
        }
        catch( REFERENCE_BOUNDARY& e )
        {
            if( !diagnostic )
            {
                e.CaptureUnwind( ctx );
                throw;
            }
            results.push_back( { { "error", Error( e ) } } );
        }
        catch( const std::bad_alloc& )
        {
            if( !diagnostic )
                throw;
            results.push_back( { { "error", { { "kind", "resource" }, { "message", "ZOOM_MENU allocation" } } } } );
        }
    }
    return { { "qualification", "diagnostic dependency seam" }, { "results", results }, { "events", ctx.events } };
}
JSON Submenus( const JSON& v )
{
    Keys( v, { "op", "owners", "steps" } );
    TOOL_INTERACTIVE                    tool;
    TOOL_MENU                           menu( tool );
    std::array<std::shared_ptr<int>, 8> roots;
    for( int i = 0; i < 8; ++i )
        roots[i] = std::make_shared<int>( i + 1 );
    for( const auto& v : List( v.at( "owners" ) ) )
    {
        int n = Int( v, "owner" );
        if( n < 0 || n > 8 )
            Fail( "integer out of range: owner" );
        // A legal shared_ptr alias to a real int owner; no ACTION_MENU object is
        // invented or dereferenced. The getter only returns lifetime-managing storage.
        if( n )
            menu.GetSubMenus().emplace_back( roots[n - 1], reinterpret_cast<ACTION_MENU*>( roots[n - 1].get() ) );
        else
            menu.GetSubMenus().emplace_back();
    }
    JSON results = JSON::array();
    auto counts = [&]()
    {
        JSON c = JSON::array();
        for( const auto& r : roots )
            c.push_back( r.use_count() );
        return c;
    };
    for( const auto& s : List( v.at( "steps" ) ) )
    {
        auto op = Text( s, "op" );
        Keys( s, { "op" } );
        if( op == "get" )
        {
            JSON owners = JSON::array();
            for( const auto& p : menu.GetSubMenus() )
            {
                int id = 0;
                for( int i = 0; i < 8; ++i )
                    if( p.get() == reinterpret_cast<ACTION_MENU*>( roots[i].get() ) )
                        id = i + 1;
                owners.push_back( id );
            }
            results.push_back( { { "owners", owners }, { "counts", counts() } } );
        }
        else if( op == "reverse" )
            std::reverse( menu.GetSubMenus().begin(), menu.GetSubMenus().end() );
        else if( op == "clear" )
            menu.GetSubMenus().clear();
        else if( op == "copy_first" )
        {
            if( menu.GetSubMenus().empty() )
                Fail( "undefined: empty submenu front" );
            menu.GetSubMenus().push_back( menu.GetSubMenus().front() );
        }
        else
            Fail( "unknown step" );
    }
    menu.GetSubMenus().clear();
    return { { "qualification", "shared owner alias fixture" }, { "results", results }, { "after", counts() } };
}
JSON RunOwned( const JSON& v )
{
    auto op = Text( v, "op" );
    if( op == "manager_fixture" )
        return ManagerFixture( v );
    if( op == "holder_fixture" )
        return HolderFixture( v );
    if( op == "submenus_fixture" )
        return Submenus( v );
    if( op == "actions" || op == "actions_probe" )
        return Actions( v, op == "actions_probe" );
    if( op == "pusher_fixture" || op == "pusher_probe" )
        return Pusher( v, op == "pusher_probe" );
    if( op == "pusher_child_failure_probe" )
        return Pusher( v, true, true );
    if( op == "zoom_fixture" || op == "zoom_probe" )
        return Zoom( v, op == "zoom_probe" );
    if( op == "construct" )
    {
        Keys( v, { "op", "class" } );
        auto c = Text( v, "class" );
        if( c == "TOOL_EVENT" )
            throw REFERENCE_BOUNDARY( "TOOL_EVENT::init", "common.tool.application.ui.p007", { { "class", c } }, true );
        if( c != "TOOL_MANAGER" && c != "TOOLS_HOLDER" && c != "TOOL_MENU" && c != "ZOOM_MENU" )
            Fail( "unknown class" );
        throw REFERENCE_BOUNDARY( c + "::" + c, OWNER, { { "class", c } }, true );
    }
    Fail( "unknown operation" );
}
JSON Run( const JSON& v )
{
    try
    {
        return RunOwned( v );
    }
    catch( const REFERENCE_BOUNDARY& boundary )
    {
        return boundary.Observation();
    }
}
} // namespace tool_p005

// Adapter-local boundaries. These symbols are renamed and are never definitions of
// the real KiCad public constructors/methods. Only owned header bodies are qualified.
TOOL_MANAGER::TOOL_MANAGER() = default;
TOOL_MANAGER::~TOOL_MANAGER() = default;
TOOL_BASE* TOOL_MANAGER::FindTool( int id ) const
{
    throw tool_p005::REFERENCE_BOUNDARY( "TOOL_MANAGER::FindTool(int)", tool_p005::OWNER, { { "id", id } } );
}
bool TOOL_MANAGER::doRunAction( const std::string& name, bool now, const ki::any& p, COMMIT* commit )
{
    using namespace tool_p005;
    auto&       c = *context;
    JSON        value = nullptr;
    std::string type = p.type().name();
    if( p.type() == typeid( int ) )
    {
        value = ki::any_cast<int>( p );
        type = "i";
    }
    else if( p.type() == typeid( PROBE ) )
    {
        value = ki::any_cast<const PROBE&>( p ).value;
        type = p.type().name();
    }
    else if( p.type() == typeid( COMMIT* ) )
    {
        value = Id( ki::any_cast<COMMIT*>( p ) );
        type = "P6COMMIT";
    }
    c.events.push_back( { "dispatch", { "name", name }, now, type, value, Id( commit ), false } );
    if( !c.diagnostic )
        throw REFERENCE_BOUNDARY( "TOOL_MANAGER::doRunAction", OWNER,
                                  { { "target", { "name", name } },
                                    { "now", now },
                                    { "type", p.type().name() },
                                    { "value", value },
                                    { "commit", Id( commit ) },
                                    { "api", false } } );
    if( c.fail )
        throw THROWN( "dispatch" );
    return c.answer;
}
bool TOOL_MANAGER::doRunAction( const TOOL_ACTION&, bool now, const ki::any& p, COMMIT* commit, bool api )
{
    using namespace tool_p005;
    auto&       c = *context;
    JSON        value = nullptr;
    std::string type = p.type().name();
    if( p.type() == typeid( int ) )
    {
        value = ki::any_cast<int>( p );
        type = "i";
    }
    else if( p.type() == typeid( PROBE ) )
    {
        value = ki::any_cast<const PROBE&>( p ).value;
        type = p.type().name();
    }
    else if( p.type() == typeid( COMMIT* ) )
    {
        value = Id( ki::any_cast<COMMIT*>( p ) );
        type = "P6COMMIT";
    }
    c.events.push_back( { "dispatch", { "action", 7 }, now, type, value, Id( commit ), api } );
    if( !c.diagnostic )
        throw REFERENCE_BOUNDARY( "TOOL_MANAGER::doRunAction", OWNER,
                                  { { "target", { "action", 7 } },
                                    { "now", now },
                                    { "type", p.type().name() },
                                    { "value", value },
                                    { "commit", Id( commit ) },
                                    { "api", api } } );
    if( c.fail )
        throw THROWN( "dispatch" );
    return c.answer;
}
TOOLS_HOLDER::TOOLS_HOLDER() :
        m_toolManager( nullptr ),
        m_actions( nullptr ),
        m_toolDispatcher( nullptr ),
        m_immediateActions( true ),
        m_dragAction( MOUSE_DRAG_ACTION::SELECT ),
        m_moveWarpsCursor( true )
{
}
void TOOLS_HOLDER::RegisterUIUpdateHandler( const TOOL_ACTION&, const ACTION_CONDITIONS& )
{
    throw std::logic_error( "unreachable action handler" );
}
void TOOLS_HOLDER::UnregisterUIUpdateHandler( const TOOL_ACTION& )
{
    throw std::logic_error( "unreachable action unhandler" );
}
void tool_p005::PushBoundary( const TOOL_EVENT& event )
{
    using namespace tool_p005;
    auto& c = *context;
    c.events.push_back( { "push", EventData( event ) } );
    if( !c.diagnostic )
        throw REFERENCE_BOUNDARY( "TOOLS_HOLDER::PushTool", OWNER, { { "event", EventData( event ) } } );
    if( c.pushFail )
        throw THROWN( "push" );
}
void tool_p005::PopBoundary( const TOOL_EVENT& event )
{
    using namespace tool_p005;
    auto& c = *context;
    c.events.push_back( { "pop", EventData( event ) } );
    if( c.popFail )
        throw THROWN( "pop" );
}
void TOOLS_HOLDER::ShowChangedLanguage()
{
    throw std::logic_error( "unreachable language" );
}
void TOOLS_HOLDER::CommonSettingsChanged( int )
{
    throw std::logic_error( "unreachable settings" );
}
void TOOL_EVENT::init()
{
    using namespace tool_p005;
    this->*Get( EventPass{} ) = false;
    this->*Get( EventPosition{} ) = false;
    this->*Get( EventForce{} ) = false;
    this->*Get( EventReactivate{} ) = false;
}
TOOL_ACTION::TOOL_ACTION() :
        m_scope( AS_GLOBAL ),
        m_defaultHotKey( 0 ),
        m_defaultHotKeyAlt( 0 ),
        m_hotKey( 0 ),
        m_hotKeyAlt( 0 ),
        m_id( 0 ),
        m_flags( AF_NONE )
{
}
TOOL_ACTION::TOOL_ACTION( const std::string& name, TOOL_ACTION_SCOPE scope, int hotkey, const std::string& legacy,
                          const wxString& text, const wxString& tooltip, BITMAPS icon, TOOL_ACTION_FLAGS flags ) :
        m_name( name ),
        m_scope( scope ),
        m_defaultHotKey( hotkey ),
        m_defaultHotKeyAlt( 0 ),
        m_hotKey( hotkey ),
        m_hotKeyAlt( 0 ),
        m_legacyName( legacy ),
        m_friendlyName( text ),
        m_tooltip( tooltip ),
        m_icon( icon ),
        m_id( 0 ),
        m_flags( flags )
{
    using namespace tool_p005;
    context->events.push_back( { "construct_action", name, static_cast<int>( scope ), hotkey, legacy,
                                 text.ToStdString(), tooltip.ToStdString(), static_cast<unsigned int>( icon ),
                                 static_cast<int>( flags ) } );
    if( !context->diagnostic )
        throw REFERENCE_BOUNDARY( "TOOL_ACTION::TOOL_ACTION(string,...)", "common.tool.application.ui.p007",
                                  { { "name", name },
                                    { "scope", static_cast<int>( scope ) },
                                    { "hotkey", hotkey },
                                    { "legacy", legacy },
                                    { "text", text.ToStdString() },
                                    { "tooltip", tooltip.ToStdString() },
                                    { "icon", static_cast<unsigned int>( icon ) },
                                    { "flags", static_cast<int>( flags ) } },
                                  true );
    if( context->conversionFail )
        throw THROWN( "action-constructor" );
}
TOOL_ACTION::~TOOL_ACTION()
{
    if( tool_p005::context && m_name == "fixture.action" )
        tool_p005::context->events.push_back( { "destroy_action" } );
}
TOOL_MENU::TOOL_MENU( TOOL_INTERACTIVE& tool ) :
        m_tool( tool )
{
}
TOOL_MENU::~TOOL_MENU() = default;
ZOOM_MENU::ZOOM_MENU( EDA_DRAW_FRAME* parent ) :
        m_parent( parent )
{
    using namespace tool_p005;
    if( context->fixtureConstruction )
        return;
    context->events.push_back( { "construct_zoom", Id( parent ) } );
    if( !context->diagnostic )
        throw REFERENCE_BOUNDARY( "ZOOM_MENU::ZOOM_MENU", OWNER, { { "parent", Id( parent ) } } );
}
void ZOOM_MENU::UpdateTitle()
{
    throw std::logic_error( "unreachable zoom title" );
}
OPT_TOOL_EVENT ZOOM_MENU::eventHandler( const wxMenuEvent& )
{
    throw std::logic_error( "unreachable zoom event" );
}
void ZOOM_MENU::update()
{
    throw std::logic_error( "unreachable zoom update" );
}
void* ACTION_MENU::operator new( std::size_t size )
{
    using namespace tool_p005;
    auto& c = *context;
    c.events.push_back( { "allocate" } );
    if( c.allocFail )
        throw std::bad_alloc();
    auto* p = ::operator new( size );
    c.allocations.emplace( p, ++c.counter );
    return p;
}
void ACTION_MENU::operator delete( void* p ) noexcept
{
    using namespace tool_p005;
    if( context && !context->diagnostic )
        context->events.push_back( { "release_failed" } );
    if( context )
        context->allocations.erase( p );
    ::operator delete( p );
}
// Uncalled selection virtual slots: genuine header class/inline constructor, real
// VIEW_GROUP base. They fail closed; selection.cpp is not silently co-ported.
void SELECTION::Add( EDA_ITEM* )
{
    throw std::logic_error( "unreachable selection Add" );
}
void SELECTION::Remove( EDA_ITEM* )
{
    throw std::logic_error( "unreachable selection Remove" );
}
KIGFX::VIEW_ITEM* SELECTION::GetItem( unsigned int ) const
{
    throw std::logic_error( "unreachable selection GetItem" );
}
VECTOR2I SELECTION::GetCenter() const
{
    throw std::logic_error( "unreachable selection GetCenter" );
}
BOX2I SELECTION::GetBoundingBox() const
{
    throw std::logic_error( "unreachable selection GetBoundingBox" );
}
const std::vector<KIGFX::VIEW_ITEM*> SELECTION::updateDrawList() const
{
    throw std::logic_error( "unreachable selection draw list" );
}

namespace oracle
{
void RegisterToolFrameworkP005( REGISTRY& registry )
{
    registry.Add( tool_p005::UNIT, "include/tool/{tool_manager,tool_menu,tools_holder,zoom_menu}.h", tool_p005::Run );
}
} // namespace oracle

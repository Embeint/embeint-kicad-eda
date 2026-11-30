// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.preview_items.application.ui.p001: the pinned
// include/preview_items headers anchor_debug.h, angle_item.h, arc_assistant.h,
// bezier_assistant.h, construction_geom.h, ellipse_assistant.h, mirror_axis_item.h,
// multistep_geom_manager.h, ruler_item.h, selection_area.h, simple_overlay_item.h,
// snap_indicator.h and two_point_assistant.h, all included unchanged so every inline body
// compiles here.
//
// - "constants": the GEOM_SHAPE enumerators, SELECTION_AREA::SelectionLayer, and the values of
//   the co-ported constants the header bodies name: LAYER_SELECT_OVERLAY and LAYER_GP_OVERLAY
//   (the assistants' ViewGetLayers) and POINT_TYPE::PT_NONE (SNAP_INDICATOR's m_snapTypes
//   initialiser).
// - "geom_shape": static_cast of an int to GEOM_SHAPE, its value read back and the enumerator
//   it equals (if any). GEOM_SHAPE is scoped, so its underlying type is int and it takes every
//   int.
// - "multistep": constructs a TEST_MANAGER, a MULTISTEP_GEOM_MANAGER subclass (the role of the
//   editors' ARC_GEOM_MANAGER and the others) whose acceptPoint replies are scripted by the
//   request and whose getMaxStep returns the request's constant, and that either inherits the
//   header's rejectRegresses or overrides it with a constant (TEST_MANAGER_REJECT). Each
//   override records its call, with the step and last point it observes. The adapter reads the
//   in-class initialisers, runs a program of the header's members (Reset through the base
//   pointer, so the virtual dispatch reaches the header body), then deletes the manager through
//   MULTISTEP_GEOM_MANAGER*, whose virtual destructor reaches ~TEST_MANAGER (recorded).
//   performStep clamps with std::clamp( m_step, 0, getMaxStep() ), undefined when getMaxStep()
//   is negative: the step that would reach it (RemoveLastPoint, or AddPoint locked in and
//   accepted or regressing) is refused before it runs. Its m_step += 1 cannot overflow:
//   m_step stays in 0..getMaxStep() and a program has at most LIMIT steps.
//
// No EDA_ITEM-derived class of these headers is constructed: EDA_ITEM's constructors are in
// common/eda_item.cpp (common.application.ui.p013), whose static EDA_ITEM_DESC registers
// EDA_ITEM's properties with the PROPERTY_MANAGER the properties adapter records, and every
// derived constructor is in common/preview_items/*.cpp. See
// port/findings/preview-items-header-port.md. rust/kicad-preview-items-shim mirrors this file's
// validation order and messages.
#include "registry.h"
// mirror_axis_item.h's inline drawPreviewShape calls GAL members without including the GAL
// header; its one user, pcbnew/tools/edit_tool.cpp, includes it first, as here.
#include <gal/graphics_abstraction_layer.h>
#include <view/view.h>
#include <preview_items/anchor_debug.h>
#include <preview_items/angle_item.h>
#include <preview_items/arc_assistant.h>
#include <preview_items/bezier_assistant.h>
#include <preview_items/construction_geom.h>
#include <preview_items/ellipse_assistant.h>
#include <preview_items/mirror_axis_item.h>
#include <preview_items/multistep_geom_manager.h>
#include <preview_items/ruler_item.h>
#include <preview_items/selection_area.h>
#include <preview_items/simple_overlay_item.h>
#include <preview_items/snap_indicator.h>
#include <preview_items/two_point_assistant.h>
#include <geometry/point_types.h>
#include <layer_ids.h>
#include <climits>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;

constexpr const char* PREVIEW_ITEMS_UNIT = "include.preview_items.application.ui.p001";
constexpr size_t      LIMIT = 4096;
constexpr const char* UNDEFINED = "undefined multistep operation";

[[noreturn]] void refuse( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


void checkKeys( const JSON& aValue, std::initializer_list<const char*> aKeys )
{
    if( aValue.size() != aKeys.size() )
        refuse( "unexpected or missing field" );

    for( const char* key : aKeys )
        if( !aValue.contains( key ) )
            refuse( "unexpected or missing field" );
}


const JSON& field( const JSON& aValue, const char* aKey )
{
    if( !aValue.contains( aKey ) )
        refuse( "unexpected or missing field" );

    return aValue.at( aKey );
}


const JSON& object( const JSON& aValue )
{
    if( !aValue.is_object() )
        refuse( "expected object" );

    return aValue;
}


const JSON& array( const JSON& aValue )
{
    if( !aValue.is_array() )
        refuse( "expected array" );

    return aValue;
}


std::string readOp( const JSON& aValue )
{
    if( !aValue.contains( "op" ) || !aValue.at( "op" ).is_string() )
        refuse( "expected op string" );

    return aValue.at( "op" ).get<std::string>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() )
        refuse( "integer out of range" );

    if( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT64_MAX ) )
        refuse( "integer out of range" );

    const int64_t n = aValue.get<int64_t>();

    if( n < INT_MIN || n > INT_MAX )
        refuse( "integer out of range" );

    return int( n );
}


bool readBool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        refuse( "expected bool" );

    return aValue.get<bool>();
}


JSON point( const VECTOR2I& aPoint )
{
    return JSON::array( { aPoint.x, aPoint.y } );
}


const char* geomShapeName( KIGFX::PREVIEW::GEOM_SHAPE aShape )
{
    using KIGFX::PREVIEW::GEOM_SHAPE;

    switch( aShape )
    {
    case GEOM_SHAPE::SEGMENT: return "SEGMENT";
    case GEOM_SHAPE::RECT:    return "RECT";
    case GEOM_SHAPE::ARC:     return "ARC";
    case GEOM_SHAPE::CIRCLE:  return "CIRCLE";
    case GEOM_SHAPE::POLYGON: return "POLYGON";
    case GEOM_SHAPE::CURVE:   return "CURVE";
    }

    return nullptr;
}


JSON constants()
{
    using KIGFX::PREVIEW::GEOM_SHAPE;
    JSON shapes = JSON::array();

    for( GEOM_SHAPE shape : { GEOM_SHAPE::SEGMENT, GEOM_SHAPE::RECT, GEOM_SHAPE::ARC,
                              GEOM_SHAPE::CIRCLE, GEOM_SHAPE::POLYGON, GEOM_SHAPE::CURVE } )
    {
        shapes.push_back( JSON::array( { geomShapeName( shape ), static_cast<int>( shape ) } ) );
    }

    // Copy-initialised locals read the static const member without odr-using it (the header
    // gives it no out-of-class definition).
    const int selectionLayer = KIGFX::PREVIEW::SELECTION_AREA::SelectionLayer;
    const int selectOverlay = LAYER_SELECT_OVERLAY;
    const int gpOverlay = LAYER_GP_OVERLAY;
    const int ptNone = POINT_TYPE::PT_NONE;

    return JSON{ { "geom_shape", shapes },
                 { "selection_layer", selectionLayer },
                 { "layer_select_overlay", selectOverlay },
                 { "layer_gp_overlay", gpOverlay },
                 { "pt_none", ptNone } };
}


JSON runGeomShape( const JSON& aInput )
{
    checkKeys( aInput, { "op", "value" } );
    const int  value = readInt( field( aInput, "value" ) );
    const auto shape = static_cast<KIGFX::PREVIEW::GEOM_SHAPE>( value );
    const char* name = geomShapeName( shape );

    return JSON{ { "value", static_cast<int>( shape ) },
                 { "name", name ? JSON( name ) : JSON( nullptr ) } };
}


/// The scripted subclass: acceptPoint replies in order, getMaxStep is a constant. Every
/// override records its call with the state it can observe (getStep() and GetLastPoint()).
class TEST_MANAGER : public KIGFX::PREVIEW::MULTISTEP_GEOM_MANAGER
{
public:
    TEST_MANAGER( int aMaxStep, std::vector<bool> aAccept, JSON& aCalls ) :
            m_calls( aCalls ), m_maxStep( aMaxStep ), m_accept( std::move( aAccept ) )
    {
    }

    ~TEST_MANAGER() override { m_calls.push_back( JSON::array( { "~TEST_MANAGER" } ) ); }

    using MULTISTEP_GEOM_MANAGER::getStep;
    using MULTISTEP_GEOM_MANAGER::setGeometryChanged;

    /// The reply the next acceptPoint call gives.
    bool NextAccept() const { return m_accept.at( m_next ); }

protected:
    JSON& m_calls;

private:
    bool acceptPoint( const VECTOR2I& aPt ) override
    {
        const bool reply = m_accept.at( m_next++ );
        m_calls.push_back( JSON::array( { "acceptPoint", point( aPt ), getStep(),
                                          point( GetLastPoint() ), reply } ) );
        return reply;
    }

    int getMaxStep() const override
    {
        m_calls.push_back( JSON::array( { "getMaxStep", getStep() } ) );
        return m_maxStep;
    }

    int               m_maxStep;
    std::vector<bool> m_accept;
    size_t            m_next = 0;
};


/// TEST_MANAGER with rejectRegresses overridden to return a constant.
class TEST_MANAGER_REJECT : public TEST_MANAGER
{
public:
    TEST_MANAGER_REJECT( int aMaxStep, std::vector<bool> aAccept, bool aReject, JSON& aCalls ) :
            TEST_MANAGER( aMaxStep, std::move( aAccept ), aCalls ), m_reject( aReject )
    {
    }

private:
    bool rejectRegresses() const override
    {
        m_calls.push_back( JSON::array( { "rejectRegresses", getStep(), m_reject } ) );
        return m_reject;
    }

    bool m_reject;
};


enum class MS_OP
{
    ADD_POINT,
    REMOVE_LAST_POINT,
    RESET,
    IS_RESET,
    IS_COMPLETE,
    GET_LAST_POINT,
    HAS_GEOMETRY_CHANGED,
    CLEAR_GEOMETRY_CHANGED,
    SET_GEOMETRY_CHANGED,
    GET_STEP
};


struct MS_STEP
{
    MS_OP    op;
    VECTOR2I point;
    bool     lockIn = false;
};


MS_STEP readStep( const JSON& aStep )
{
    const JSON&       step = object( aStep );
    const std::string op = readOp( step );

    if( op == "add_point" )
    {
        checkKeys( step, { "op", "x", "y", "lock_in" } );
        const int  x = readInt( field( step, "x" ) );
        const int  y = readInt( field( step, "y" ) );
        const bool lockIn = readBool( field( step, "lock_in" ) );
        return MS_STEP{ MS_OP::ADD_POINT, VECTOR2I( x, y ), lockIn };
    }

    static const std::pair<const char*, MS_OP> simple[] = {
        { "remove_last_point", MS_OP::REMOVE_LAST_POINT },
        { "reset", MS_OP::RESET },
        { "is_reset", MS_OP::IS_RESET },
        { "is_complete", MS_OP::IS_COMPLETE },
        { "get_last_point", MS_OP::GET_LAST_POINT },
        { "has_geometry_changed", MS_OP::HAS_GEOMETRY_CHANGED },
        { "clear_geometry_changed", MS_OP::CLEAR_GEOMETRY_CHANGED },
        { "set_geometry_changed", MS_OP::SET_GEOMETRY_CHANGED },
        { "get_step", MS_OP::GET_STEP },
    };

    for( const auto& [name, kind] : simple )
    {
        if( op == name )
        {
            checkKeys( step, { "op" } );
            return MS_STEP{ kind, VECTOR2I(), false };
        }
    }

    refuse( "unknown step" );
}


JSON state( const TEST_MANAGER& aMgr )
{
    return JSON{ { "step", aMgr.getStep() },
                 { "last", point( aMgr.GetLastPoint() ) },
                 { "changed", aMgr.HasGeometryChanged() } };
}


JSON runMultistep( const JSON& aInput )
{
    checkKeys( aInput, { "op", "max_step", "reject_regresses", "accept", "steps" } );
    const int   maxStep = readInt( field( aInput, "max_step" ) );
    const JSON& rejectValue = field( aInput, "reject_regresses" );
    std::optional<bool> reject;

    if( !rejectValue.is_null() )
        reject = readBool( rejectValue );

    const JSON& acceptValue = array( field( aInput, "accept" ) );

    if( acceptValue.size() > LIMIT )
        refuse( "too many accept replies" );

    std::vector<bool> accept;

    for( const JSON& reply : acceptValue )
        accept.push_back( readBool( reply ) );

    const JSON& stepValues = array( field( aInput, "steps" ) );

    if( stepValues.size() > LIMIT )
        refuse( "too many steps" );

    std::vector<MS_STEP> steps;
    size_t               acceptCalls = 0;

    for( const JSON& stepValue : stepValues )
    {
        steps.push_back( readStep( stepValue ) );

        if( steps.back().op == MS_OP::ADD_POINT || steps.back().op == MS_OP::REMOVE_LAST_POINT )
            ++acceptCalls;
    }

    if( acceptCalls != accept.size() )
        refuse( "accept replies do not match the acceptPoint calls" );

    JSON                                                      calls = JSON::array();
    std::unique_ptr<KIGFX::PREVIEW::MULTISTEP_GEOM_MANAGER> owner;
    TEST_MANAGER*                                             mgr = nullptr;

    if( reject )
    {
        auto made = std::make_unique<TEST_MANAGER_REJECT>( maxStep, accept, *reject, calls );
        mgr = made.get();
        owner = std::move( made );
    }
    else
    {
        auto made = std::make_unique<TEST_MANAGER>( maxStep, accept, calls );
        mgr = made.get();
        owner = std::move( made );
    }

    KIGFX::PREVIEW::MULTISTEP_GEOM_MANAGER* base = owner.get();
    const JSON initial = state( *mgr );
    JSON       results = JSON::array();

    for( const MS_STEP& step : steps )
    {
        calls = JSON::array();
        JSON value = nullptr;

        switch( step.op )
        {
        case MS_OP::ADD_POINT:
        {
            // performStep is reached when the point is locked in and accepted, or rejected by a
            // manager whose rejected points regress.
            const bool accepted = mgr->NextAccept();

            if( step.lockIn && ( accepted || reject.value_or( true ) ) && maxStep < 0 )
                refuse( UNDEFINED );

            base->AddPoint( step.point, step.lockIn );
            break;
        }

        case MS_OP::REMOVE_LAST_POINT:
            if( maxStep < 0 )
                refuse( UNDEFINED );

            base->RemoveLastPoint();
            break;

        case MS_OP::RESET:                  base->Reset();                         break;
        case MS_OP::IS_RESET:               value = base->IsReset();               break;
        case MS_OP::IS_COMPLETE:            value = base->IsComplete();            break;
        case MS_OP::GET_LAST_POINT:         value = point( base->GetLastPoint() ); break;
        case MS_OP::HAS_GEOMETRY_CHANGED:   value = base->HasGeometryChanged();    break;
        case MS_OP::CLEAR_GEOMETRY_CHANGED: base->ClearGeometryChanged();          break;
        case MS_OP::SET_GEOMETRY_CHANGED:   mgr->setGeometryChanged();             break;
        case MS_OP::GET_STEP:               value = mgr->getStep();                break;
        }

        results.push_back( JSON{ { "calls", calls }, { "value", value },
                                 { "state", state( *mgr ) } } );
    }

    calls = JSON::array();
    owner.reset();

    return JSON{ { "initial", initial }, { "steps", results }, { "destroy", calls } };
}


JSON run( const JSON& aInput )
{
    const JSON&       input = object( aInput );
    const std::string op = readOp( input );

    if( op == "constants" )
    {
        checkKeys( input, { "op" } );
        return constants();
    }

    if( op == "geom_shape" )
        return runGeomShape( input );

    if( op == "multistep" )
        return runMultistep( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterPreviewItemsP001( REGISTRY& aRegistry )
{
    aRegistry.Add( PREVIEW_ITEMS_UNIT, "preview_items/multistep_geom_manager.h", run );
}
} // namespace oracle

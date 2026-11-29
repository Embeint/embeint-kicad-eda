// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.view.application.thin.replacement.p001: the inline bodies
// of the pinned include/view/view_item.h, view_group.h, view_overlay.h and view_rtree.h.
//
// - "constants": the VIEW_UPDATE_FLAGS and VIEW_VISIBILITY_FLAGS enumerators and the protected
//   LOD_HIDE / LOD_SHOW constants (read through a subclass), doubles as their IEEE bits.
// - "item": constructs one TEST_ITEM, a VIEW_ITEM subclass that only implements the pure
//   virtuals (inheriting the constructor with its default arguments), and runs a program of
//   member calls on it; ViewGetLOD and ViewDraw are called through VIEW_ITEM* with a null VIEW.
// - "rtree": runs a program of KIGFX::VIEW_RTREE calls on one tree over the pinned
//   DYNAMIC_RTREE. Items are indices into an array of distinct TEST_ITEMs (or null); boxes are
//   [x, y, w, h] (BOX2I(), SetOrigin( x, y ), SetSize( w, h )), "max" (SetMaximum()) or
//   "default" (BOX2I()).
// - "group": constructs one VIEW_GROUP( nullptr ) and runs SetLayer (inline) and ViewGetLayers
//   (common/view/view_group.cpp, which returns { m_layer }) through VIEW_GROUP*.
// - "overlay": constructs one VIEW_OVERLAY and runs GetStrokeColor / GetFillColor (inline) and
//   SetStrokeColor / SetFillColor (common/view/view_overlay.cpp); a colour is the four IEEE bit
//   patterns of r, g, b, a, assigned to a default COLOR4D's public members (the four-argument
//   constructor would assert on its range).
//
// The VIEW_ITEM, VIEW_GROUP and VIEW_OVERLAY vtables, constructors and members come from the
// pinned common/view/view_item.cpp, view_group.cpp and view_overlay.cpp (view-reference
// archive). No item, group or overlay is ever destroyed: ~VIEW_ITEM calls VIEW::OnDestroy,
// which belongs to the unported VIEW and fails closed here (reference/view_unreachable.cpp),
// as do the four VIEW members only VIEW_GROUP::ViewDraw reaches.
//
// A step whose evaluation reaches undefined signed arithmetic (a BOX2I getter or Normalize
// overflowing ecoord_type) is refused with "undefined view operation" before it runs.
// rust/kicad-view-shim mirrors this file's validation order and messages.
//
// Not guarded: DYNAMIC_RTREE's own int64_t area/overlap arithmetic in Insert and Remove, as in
// the accepted dynamic_rtree adapter. The public cases stay where the Rust port, which checks
// every such operation, reports none. BulkLoad's floating conversions are always defined here:
// every entry has min <= max, so each centre lies in [lo, hi] and scales into [0, UINT32_MAX].
#include "registry.h"
#include <view/view_group.h>
#include <view/view_item.h>
#include <view/view_overlay.h>
#include <view/view_rtree.h>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;

constexpr const char* VIEW_HEADERS_UNIT = "include.view.application.thin.replacement.p001";
constexpr size_t      LIMIT = 4096;
constexpr const char* UNDEFINED = "undefined view operation";

[[noreturn]] void refuse( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


class TEST_ITEM : public KIGFX::VIEW_ITEM
{
public:
    using VIEW_ITEM::VIEW_ITEM;

    wxString         GetClass() const override { return wxT( "TEST_ITEM" ); }
    const BOX2I      ViewBBox() const override { return BOX2I(); }
    std::vector<int> ViewGetLayers() const override { return {}; }

    static double LodHide() { return LOD_HIDE; }
    static double LodShow() { return LOD_SHOW; }
};


// Never deleted (see the file comment); allocated on first use.
TEST_ITEM* items()
{
    static TEST_ITEM* storage = new TEST_ITEM[LIMIT];
    return storage;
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


std::string readOp( const JSON& aValue )
{
    if( !aValue.contains( "op" ) || !aValue.at( "op" ).is_string() )
        refuse( "expected op string" );

    return aValue.at( "op" ).get<std::string>();
}


bool isInt64( const JSON& aValue )
{
    if( !aValue.is_number_integer() )
        return false;

    return !aValue.is_number_unsigned() || aValue.get<uint64_t>() <= uint64_t( INT64_MAX );
}


int readInt( const JSON& aValue )
{
    if( !isInt64( aValue ) )
        refuse( "integer out of range" );

    const int64_t n = aValue.get<int64_t>();

    if( n < INT_MIN || n > INT_MAX )
        refuse( "integer out of range" );

    return int( n );
}


int64_t readInt64( const JSON& aValue )
{
    if( !isInt64( aValue ) )
        refuse( "integer out of range" );

    return aValue.get<int64_t>();
}


bool readBool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        refuse( "expected bool" );

    return aValue.get<bool>();
}


const JSON& array( const JSON& aValue )
{
    if( !aValue.is_array() )
        refuse( "expected array" );

    return aValue;
}


double decodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        refuse( "invalid hex" );

    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


const JSON& readSteps( const JSON& aValue )
{
    const JSON& steps = array( aValue );

    if( steps.size() > LIMIT )
        refuse( "too many steps" );

    return steps;
}


JSON constants()
{
    using namespace KIGFX;
    return JSON{ { "update_flags", JSON::array( { NONE, APPEARANCE, COLOR, GEOMETRY, LAYERS,
                                                   INITIAL_ADD, REPAINT, ALL } ) },
                 { "visibility_flags", JSON::array( { VISIBLE, HIDDEN, OVERLAY_HIDDEN } ) },
                 { "lod_hide", bits( TEST_ITEM::LodHide() ) },
                 { "lod_show", bits( TEST_ITEM::LodShow() ) } };
}


JSON runItem( const JSON& aInput )
{
    checkKeys( aInput, { "op", "args", "steps" } );
    const JSON& args = array( field( aInput, "args" ) );
    TEST_ITEM*  item = nullptr;

    // Leaked on purpose: destruction would reach VIEW::OnDestroy (see the file comment).
    if( args.empty() )
        item = new TEST_ITEM();
    else if( args.size() == 1 )
        item = new TEST_ITEM( readBool( args[0] ) );
    else if( args.size() == 2 )
    {
        const bool sch = readBool( args[0] );
        const bool board = readBool( args[1] );
        item = new TEST_ITEM( sch, board );
    }
    else
        refuse( "too many arguments" );

    KIGFX::VIEW_ITEM* base = item;
    JSON              out = JSON::array();

    for( const JSON& rawStep : readSteps( field( aInput, "steps" ) ) )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "is_sch_item" )
        {
            checkKeys( step, { "op" } );
            out.push_back( item->IsSCH_ITEM() );
        }
        else if( op == "is_board_item" )
        {
            checkKeys( step, { "op" } );
            out.push_back( item->IsBOARD_ITEM() );
        }
        else if( op == "view_priv_data" )
        {
            checkKeys( step, { "op" } );
            out.push_back( item->viewPrivData() ? JSON( "non-null" ) : JSON( nullptr ) );
        }
        else if( op == "set_forced_transparency" )
        {
            checkKeys( step, { "op", "value" } );
            item->SetForcedTransparency( decodeBits( field( step, "value" ) ) );
            out.push_back( nullptr );
        }
        else if( op == "get_forced_transparency" )
        {
            checkKeys( step, { "op" } );
            out.push_back( bits( item->GetForcedTransparency() ) );
        }
        else if( op == "view_get_lod" )
        {
            checkKeys( step, { "op", "layer" } );
            const int layer = readInt( field( step, "layer" ) );
            out.push_back( bits( base->ViewGetLOD( layer, nullptr ) ) );
        }
        else if( op == "view_draw" )
        {
            checkKeys( step, { "op", "layer" } );
            const int layer = readInt( field( step, "layer" ) );
            base->ViewDraw( layer, nullptr );
            out.push_back( nullptr );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "steps", out } };
}


KIGFX::VIEW_ITEM* readItem( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    if( !aValue.is_number_unsigned() || aValue.get<uint64_t>() >= LIMIT )
        refuse( "invalid item" );

    return &items()[aValue.get<uint64_t>()];
}


JSON writeItem( KIGFX::VIEW_ITEM* aItem )
{
    if( !aItem )
        return nullptr;

    return static_cast<uint64_t>( static_cast<TEST_ITEM*>( aItem ) - items() );
}


BOX2I readBox( const JSON& aValue )
{
    BOX2I box;

    if( aValue.is_string() && aValue.get<std::string>() == "default" )
        return box;

    if( aValue.is_string() && aValue.get<std::string>() == "max" )
    {
        box.SetMaximum();
        return box;
    }

    if( !aValue.is_array() || aValue.size() != 4 )
        refuse( "expected box" );

    const int     x = readInt( aValue[0] );
    const int     y = readInt( aValue[1] );
    const int64_t w = readInt64( aValue[2] );
    const int64_t h = readInt64( aValue[3] );
    box.SetOrigin( x, y );
    box.SetSize( w, h );
    return box;
}


// ecoord_type( coord ) + size, as GetRight()/GetBottom() evaluate it before KiCheckedCast.
void guardSum( int aCoord, int64_t aSize )
{
    const __int128 sum = __int128( aCoord ) + aSize;

    if( sum < INT64_MIN || sum > INT64_MAX )
        refuse( UNDEFINED );
}


// The GetX()/GetRight()/GetY()/GetBottom() calls every VIEW_RTREE member makes on a box.
void guardCorners( const BOX2I& aBox )
{
    guardSum( aBox.GetX(), aBox.GetWidth() );
    guardSum( aBox.GetY(), aBox.GetHeight() );
}


// BOX2::Normalize() on a copy, as operator== evaluates it: height first, then width.
void guardNormalize( const BOX2I& aBox )
{
    const int64_t sizes[2] = { aBox.GetHeight(), aBox.GetWidth() };
    const int     coords[2] = { aBox.GetY(), aBox.GetX() };

    for( int i = 0; i < 2; ++i )
    {
        if( sizes[i] >= 0 )
            continue;

        if( sizes[i] == INT64_MIN )
            refuse( UNDEFINED );

        const __int128 moved = __int128( coords[i] ) + sizes[i];

        if( moved < INT64_MIN || moved > INT64_MAX )
            refuse( UNDEFINED );
    }
}


struct RECORDER
{
    std::vector<KIGFX::VIEW_ITEM*> hits;
    uint64_t                       stop;

    bool operator()( KIGFX::VIEW_ITEM* aItem )
    {
        hits.push_back( aItem );
        return stop == 0 || hits.size() < stop;
    }
};


JSON runRtree( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    KIGFX::VIEW_RTREE tree;
    JSON              out = JSON::array();

    for( const JSON& rawStep : readSteps( field( aInput, "steps" ) ) )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "insert" )
        {
            checkKeys( step, { "op", "item", "box" } );
            KIGFX::VIEW_ITEM* item = readItem( field( step, "item" ) );
            const BOX2I       box = readBox( field( step, "box" ) );
            guardCorners( box );
            tree.Insert( item, box );
            out.push_back( nullptr );
        }
        else if( op == "remove" )
        {
            checkKeys( step, { "op", "item", "box" } );
            KIGFX::VIEW_ITEM* item = readItem( field( step, "item" ) );
            const JSON&       rawBox = field( step, "box" );

            if( rawBox.is_null() )
            {
                tree.Remove( item, nullptr );
            }
            else
            {
                const BOX2I box = readBox( rawBox );
                guardCorners( box );
                tree.Remove( item, &box );
            }

            out.push_back( nullptr );
        }
        else if( op == "query" )
        {
            checkKeys( step, { "op", "box", "stop" } );
            const BOX2I box = readBox( field( step, "box" ) );
            const JSON& stop = field( step, "stop" );

            if( !stop.is_number_unsigned() || stop.get<uint64_t>() > LIMIT )
                refuse( "integer out of range" );

            guardCorners( box );
            guardNormalize( box );
            RECORDER recorder{ {}, stop.get<uint64_t>() };
            tree.Query( box, recorder );
            JSON hits = JSON::array();

            for( KIGFX::VIEW_ITEM* hit : recorder.hits )
                hits.push_back( writeItem( hit ) );

            out.push_back( hits );
        }
        else if( op == "remove_all" )
        {
            checkKeys( step, { "op" } );
            tree.RemoveAll();
            out.push_back( nullptr );
        }
        else if( op == "bulk_load" )
        {
            checkKeys( step, { "op", "entries" } );
            const JSON& entries = array( field( step, "entries" ) );

            if( entries.size() > LIMIT )
                refuse( "too many entries" );

            std::vector<std::pair<KIGFX::VIEW_ITEM*, BOX2I>> batch;

            for( const JSON& rawEntry : entries )
            {
                const JSON& entry = array( rawEntry );

                if( entry.size() != 2 )
                    refuse( "expected entry" );

                KIGFX::VIEW_ITEM* item = readItem( entry[0] );
                batch.emplace_back( item, readBox( entry[1] ) );
            }

            for( const auto& [item, box] : batch )
                guardCorners( box );

            tree.BulkLoad( batch );
            out.push_back( nullptr );
        }
        else if( op == "is_empty" )
        {
            checkKeys( step, { "op" } );
            out.push_back( tree.IsEmpty() );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "steps", out } };
}


void readColor( const JSON& aValue, KIGFX::COLOR4D& aColor )
{
    if( !aValue.is_array() || aValue.size() != 4 )
        refuse( "expected color" );

    aColor.r = decodeBits( aValue[0] );
    aColor.g = decodeBits( aValue[1] );
    aColor.b = decodeBits( aValue[2] );
    aColor.a = decodeBits( aValue[3] );
}


JSON color( const KIGFX::COLOR4D& aColor )
{
    return JSON::array( { bits( aColor.r ), bits( aColor.g ), bits( aColor.b ), bits( aColor.a ) } );
}


JSON runGroup( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    // Leaked on purpose: destruction would reach VIEW::OnDestroy (see the file comment).
    KIGFX::VIEW_GROUP* group = new KIGFX::VIEW_GROUP( nullptr );
    JSON               out = JSON::array();

    for( const JSON& rawStep : readSteps( field( aInput, "steps" ) ) )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "set_layer" )
        {
            checkKeys( step, { "op", "layer" } );
            group->SetLayer( readInt( field( step, "layer" ) ) );
            out.push_back( nullptr );
        }
        else if( op == "view_get_layers" )
        {
            checkKeys( step, { "op" } );
            out.push_back( group->ViewGetLayers() );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "steps", out } };
}


JSON runOverlay( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    // Leaked on purpose: destruction would reach VIEW::OnDestroy (see the file comment).
    KIGFX::VIEW_OVERLAY* overlay = new KIGFX::VIEW_OVERLAY();
    JSON                 out = JSON::array();

    for( const JSON& rawStep : readSteps( field( aInput, "steps" ) ) )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "get_stroke_color" )
        {
            checkKeys( step, { "op" } );
            out.push_back( color( overlay->GetStrokeColor() ) );
        }
        else if( op == "get_fill_color" )
        {
            checkKeys( step, { "op" } );
            out.push_back( color( overlay->GetFillColor() ) );
        }
        else if( op == "set_stroke_color" || op == "set_fill_color" )
        {
            checkKeys( step, { "op", "color" } );
            KIGFX::COLOR4D c;
            readColor( field( step, "color" ), c );

            if( op == "set_stroke_color" )
                overlay->SetStrokeColor( c );
            else
                overlay->SetFillColor( c );

            out.push_back( nullptr );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "steps", out } };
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

    if( op == "item" )
        return runItem( input );

    if( op == "rtree" )
        return runRtree( input );

    if( op == "group" )
        return runGroup( input );

    if( op == "overlay" )
        return runOverlay( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterViewHeadersP001( REGISTRY& aRegistry )
{
    aRegistry.Add( VIEW_HEADERS_UNIT, "view/view_item.h", run );
}
} // namespace oracle

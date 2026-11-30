// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.view.application.ui.p001: the inline bodies of the pinned
// include/view/view.h and include/view/view_controls.h.
//
// - "constants": VIEW_MAX_LAYERS, TOP_LAYER_MODIFIER, the RENDER_TARGET enumerators and the
//   SCALE_USE member defaults (read through a VIEW subclass).
// - "construct": a genuine VIEW() (common/view/view.cpp) and its snapshot (see below).
// - "view": a genuine VIEW(), then the protected-member assignments of "state" (as a VIEW
//   subclass such as PCB_VIEW may make them), then a program of member calls; the reply holds
//   each step's value, every wxOnAssert call and the final snapshot. A step's virtual member
//   is called through VIEW*.
// - "vc_settings": a genuine VC_SETTINGS() (its Reset() is in common/view/view_controls.cpp).
// - "controls": a VIEW_CONTROLS subclass that implements only the pure virtuals, on a null or a
//   genuine VIEW, its m_settings replaced by "settings" unless that is null; then a program of
//   member calls through VIEW_CONTROLS*.
//
// The snapshot holds every scalar member, the layers listed in "report" (each layer's fields,
// or null for an id the view does not hold) and the set bits of m_layerVisibilityCache, so the
// Rust adapter's reconstruction of the VIEW() state is compared field by field every time.
//
// Undefined evaluations are refused with "undefined view operation" when the step reaching
// them is read: an index before m_dirtyTargets (negative target), a BASE_SET read outside the
// set, noteLodRead indexing its std::vector<bool> with m_lodProbeLayer >= VIEW_MAX_LAYERS, a
// RENDER_TARGET value outside the enumeration's values (0..7), BOX2I::GetEnd() overflowing
// ecoord_type, and a dereference of the stand-in GAL pointer (layerStateChanged and
// MarkStaticDirty test m_gal->HasRetainedScene() when m_gal is set). The stand-in GAL and
// PAINTER pointers point into a char array and are never dereferenced: m_gal is reset before
// the view is destroyed (~VIEW reaches markSceneEdited, which reads it).
//
// rust/kicad-view-shim mirrors this file's validation order and messages (src/view_ui.rs).
#include "registry.h"
#include <view/view.h>
#include <view/view_controls.h>
#include <view/view_item.h>
#include <wx/debug.h>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <memory>
#include <set>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;

constexpr const char* VIEW_UNIT = "include.view.application.ui.p001";
constexpr size_t      LIMIT = 4096;
constexpr const char* UNDEFINED = "undefined view operation";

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


// The keys of aValue are a subset of aAllowed.
void allowKeys( const JSON& aValue, std::initializer_list<const char*> aAllowed )
{
    for( const auto& [key, unused] : aValue.items() )
    {
        bool known = false;

        for( const char* allowed : aAllowed )
            known = known || key == allowed;

        if( !known )
            refuse( "unexpected or missing field" );
    }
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


int64_t readInt64( const JSON& aValue )
{
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
    {
        refuse( "integer out of range" );
    }

    return aValue.get<int64_t>();
}


int readInt( const JSON& aValue )
{
    const int64_t n = readInt64( aValue );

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


uint64_t readHex( const JSON& aValue, size_t aDigits )
{
    if( !aValue.is_string() )
        refuse( "expected hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != aDigits || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        refuse( "invalid hex" );

    return std::stoull( text, nullptr, 16 );
}


double decodeBits( const JSON& aValue )
{
    return std::bit_cast<double>( readHex( aValue, 16 ) );
}


float decodeBits32( const JSON& aValue )
{
    return std::bit_cast<float>( uint32_t( readHex( aValue, 8 ) ) );
}


JSON hex( uint64_t aValue, int aDigits )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( aDigits ) << std::setfill( '0' ) << aValue;
    return s.str();
}


JSON bits( double aValue )
{
    return hex( std::bit_cast<uint64_t>( aValue ), 16 );
}


JSON bits32( float aValue )
{
    return hex( std::bit_cast<uint32_t>( aValue ), 8 );
}


VECTOR2D readVector( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        refuse( "expected vector" );

    return VECTOR2D( decodeBits( aValue[0] ), decodeBits( aValue[1] ) );
}


JSON vector( const VECTOR2D& aValue )
{
    return JSON::array( { bits( aValue.x ), bits( aValue.y ) } );
}


// {"pos": vector, "size": vector}: BOX2D(), SetOrigin( pos ), SetSize( size ).
BOX2D readBoxD( const JSON& aValue )
{
    const JSON& box = object( aValue );
    checkKeys( box, { "pos", "size" } );
    BOX2D out;
    out.SetOrigin( readVector( box.at( "pos" ) ) );
    out.SetSize( readVector( box.at( "size" ) ) );
    return out;
}


JSON boxD( const BOX2D& aValue )
{
    return JSON{ { "pos", vector( aValue.GetOrigin() ) }, { "size", vector( aValue.GetSize() ) } };
}


// [x, y, w, h]: BOX2I(), SetOrigin( x, y ), SetSize( w, h ).
BOX2I readBoxI( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 4 )
        refuse( "expected box" );

    const int     x = readInt( aValue[0] );
    const int     y = readInt( aValue[1] );
    const int64_t w = readInt64( aValue[2] );
    const int64_t h = readInt64( aValue[3] );
    BOX2I         box;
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


const JSON& readSteps( const JSON& aValue )
{
    const JSON& steps = array( aValue );

    if( steps.size() > LIMIT )
        refuse( "too many steps" );

    return steps;
}


// ---------------------------------------------------------------------------------------------
// wxOnAssert recording.

JSON*             g_assertions = nullptr;
JSON              g_step = nullptr;
bool              g_foreignAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc,
                      const wxString& aCond, const wxString& aMsg )
{
    if( g_assertions )
    {
        if( !aFile.EndsWith( wxS( "include/view/view.h" ) ) )
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "step", g_step },
                                       { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a
/// handler is installed (wxCHECK and wxASSERT_MSG call wxOnAssert only then).
class ASSERTION_SCOPE
{
public:
    explicit ASSERTION_SCOPE( JSON& aCalls )
    {
        g_assertions = &aCalls;
        g_step = nullptr;
        g_foreignAssertion = false;
        g_wrappedHandler = wxTheAssertHandler;

        if( g_wrappedHandler )
            wxSetAssertHandler( RecordAssertion );
    }

    ~ASSERTION_SCOPE()
    {
        if( g_wrappedHandler )
            wxSetAssertHandler( g_wrappedHandler );

        g_assertions = nullptr;
        g_wrappedHandler = nullptr;
    }

    /// An assertion from another source would be outside what this adapter models.
    static void Check()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};


// ---------------------------------------------------------------------------------------------
// Stand-in pointers: distinct addresses that are never dereferenced.

char g_galStorage[LIMIT];
char g_painterStorage[LIMIT];


KIGFX::GAL* readGal( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    if( !aValue.is_number_unsigned() || aValue.get<uint64_t>() >= LIMIT )
        refuse( "invalid pointer" );

    return static_cast<KIGFX::GAL*>( static_cast<void*>( &g_galStorage[aValue.get<uint64_t>()] ) );
}


KIGFX::PAINTER* readPainter( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    if( !aValue.is_number_unsigned() || aValue.get<uint64_t>() >= LIMIT )
        refuse( "invalid pointer" );

    return static_cast<KIGFX::PAINTER*>(
            static_cast<void*>( &g_painterStorage[aValue.get<uint64_t>()] ) );
}


JSON writeGal( const KIGFX::GAL* aGal )
{
    if( !aGal )
        return nullptr;

    return uint64_t( static_cast<const char*>( static_cast<const void*>( aGal ) ) - g_galStorage );
}


JSON writePainter( const KIGFX::PAINTER* aPainter )
{
    if( !aPainter )
        return nullptr;

    return uint64_t( static_cast<const char*>( static_cast<const void*>( aPainter ) )
                     - g_painterStorage );
}


KIGFX::RENDER_TARGET readTarget( const JSON& aValue )
{
    const int value = readInt( aValue );

    // The enumeration's values are 0..7 (no fixed underlying type, largest enumerator 4).
    if( value < 0 || value > 7 )
        refuse( UNDEFINED );

    return static_cast<KIGFX::RENDER_TARGET>( value );
}


// The default bodies of VIEW_ITEM, reached with a genuine VIEW.
class TEST_ITEM : public KIGFX::VIEW_ITEM
{
public:
    wxString         GetClass() const override { return wxT( "TEST_ITEM" ); }
    const BOX2I      ViewBBox() const override { return BOX2I(); }
    std::vector<int> ViewGetLayers() const override { return {}; }
};


class PROBE_VIEW : public KIGFX::VIEW
{
public:
    static JSON Constants()
    {
        SCALE_USE use;
        return JSON{ { "view_max_layers", VIEW_MAX_LAYERS },
                     { "top_layer_modifier", TOP_LAYER_MODIFIER },
                     { "max_layers_for_view", MAX_LAYERS_FOR_VIEW },
                     { "targets", JSON::array( { KIGFX::TARGET_CACHED, KIGFX::TARGET_NONCACHED,
                                                 KIGFX::TARGET_OVERLAY, KIGFX::TARGET_TEMP,
                                                 KIGFX::TARGETS_NUMBER } ) },
                     { "scale_use", JSON{ { "read", use.read },
                                          { "lod_below", bits( use.lodBelow ) },
                                          { "lod_above", bits( use.lodAbove ) } } } };
    }

    ~PROBE_VIEW() override
    {
        // ~VIEW reaches markSceneEdited, which tests m_gal->HasRetainedScene() when set.
        m_gal = nullptr;
    }

    bool HasStandInGal() const { return m_gal != nullptr; }

    VIEW_LAYER* layer( int aKey )
    {
        auto it = m_layers.find( aKey );
        return it == m_layers.end() ? nullptr : &it->second;
    }

    void ApplyState( const JSON& aState )
    {
        const JSON& state = object( aState );
        allowKeys( state, { "dirty_targets", "target_edited", "camera_dirty_only", "scale",
                            "scale_read", "center", "boundary", "min_scale", "max_scale",
                            "mirror_x", "mirror_y", "painter", "gal", "use_draw_priority",
                            "reverse_draw_order", "next_draw_priority",
                            "has_pending_item_updates", "layer_caches_stale",
                            "scene_layers_stale", "lod_probe_layer", "enable_order_modifier",
                            "layer_visibility_cache", "layers" } );

        if( state.contains( "dirty_targets" ) )
            readFlags( state.at( "dirty_targets" ), m_dirtyTargets );

        if( state.contains( "target_edited" ) )
            readFlags( state.at( "target_edited" ), m_targetEdited );

        if( state.contains( "camera_dirty_only" ) )
            m_cameraDirtyOnly = readBool( state.at( "camera_dirty_only" ) );

        if( state.contains( "scale" ) )
            m_scale = decodeBits( state.at( "scale" ) );

        if( state.contains( "scale_read" ) )
            m_scaleRead = readBool( state.at( "scale_read" ) );

        if( state.contains( "center" ) )
            m_center = readVector( state.at( "center" ) );

        if( state.contains( "boundary" ) )
            m_boundary = readBoxD( state.at( "boundary" ) );

        if( state.contains( "min_scale" ) )
            m_minScale = decodeBits( state.at( "min_scale" ) );

        if( state.contains( "max_scale" ) )
            m_maxScale = decodeBits( state.at( "max_scale" ) );

        if( state.contains( "mirror_x" ) )
            m_mirrorX = readBool( state.at( "mirror_x" ) );

        if( state.contains( "mirror_y" ) )
            m_mirrorY = readBool( state.at( "mirror_y" ) );

        if( state.contains( "painter" ) )
            m_painter = readPainter( state.at( "painter" ) );

        if( state.contains( "gal" ) )
            m_gal = readGal( state.at( "gal" ) );

        if( state.contains( "use_draw_priority" ) )
            m_useDrawPriority = readBool( state.at( "use_draw_priority" ) );

        if( state.contains( "reverse_draw_order" ) )
            m_reverseDrawOrder = readBool( state.at( "reverse_draw_order" ) );

        if( state.contains( "next_draw_priority" ) )
            m_nextDrawPriority = readInt( state.at( "next_draw_priority" ) );

        if( state.contains( "has_pending_item_updates" ) )
            m_hasPendingItemUpdates = readBool( state.at( "has_pending_item_updates" ) );

        if( state.contains( "layer_caches_stale" ) )
            m_layerCachesStale = readBool( state.at( "layer_caches_stale" ) );

        if( state.contains( "scene_layers_stale" ) )
            m_sceneLayersStale = readBool( state.at( "scene_layers_stale" ) );

        if( state.contains( "lod_probe_layer" ) )
            m_lodProbeLayer = readInt( state.at( "lod_probe_layer" ) );

        if( state.contains( "enable_order_modifier" ) )
            m_enableOrderModifier = readBool( state.at( "enable_order_modifier" ) );

        if( state.contains( "layer_visibility_cache" ) )
        {
            const JSON& set = array( state.at( "layer_visibility_cache" ) );

            if( set.size() > size_t( VIEW_MAX_LAYERS ) )
                refuse( "too many layers" );

            m_layerVisibilityCache.reset();

            for( const JSON& raw : set )
            {
                const int pos = readInt( raw );

                if( pos < 0 || pos >= VIEW_MAX_LAYERS )
                    refuse( "invalid layer" );

                m_layerVisibilityCache.set( size_t( pos ) );
            }
        }

        if( state.contains( "layers" ) )
        {
            const JSON& layers = array( state.at( "layers" ) );

            if( layers.size() > size_t( VIEW_MAX_LAYERS ) )
                refuse( "too many layers" );

            for( const JSON& raw : layers )
            {
                const JSON& spec = object( raw );
                allowKeys( spec, { "key", "visible", "display_only", "diff_layer",
                                   "has_negatives", "rendering_order", "id", "target" } );
                VIEW_LAYER* l = layer( readInt( field( spec, "key" ) ) );

                if( !l )
                    refuse( "invalid layer" );

                if( spec.contains( "visible" ) )
                    l->visible = readBool( spec.at( "visible" ) );

                if( spec.contains( "display_only" ) )
                    l->displayOnly = readBool( spec.at( "display_only" ) );

                if( spec.contains( "diff_layer" ) )
                    l->diffLayer = readBool( spec.at( "diff_layer" ) );

                if( spec.contains( "has_negatives" ) )
                    l->hasNegatives = readBool( spec.at( "has_negatives" ) );

                if( spec.contains( "rendering_order" ) )
                    l->renderingOrder = readInt( spec.at( "rendering_order" ) );

                if( spec.contains( "id" ) )
                    l->id = readInt( spec.at( "id" ) );

                if( spec.contains( "target" ) )
                    l->target = readTarget( spec.at( "target" ) );
            }
        }
    }

    JSON Snapshot( const JSON& aReport )
    {
        JSON layers = JSON::array();

        for( const JSON& raw : aReport )
        {
            const VIEW_LAYER* l = layer( readInt( raw ) );

            if( !l )
            {
                layers.push_back( nullptr );
                continue;
            }

            layers.push_back( JSON{ { "visible", l->visible },
                                    { "display_only", l->displayOnly },
                                    { "diff_layer", l->diffLayer },
                                    { "has_negatives", l->hasNegatives },
                                    { "items", bool( l->items ) },
                                    { "rendering_order", l->renderingOrder },
                                    { "id", l->id },
                                    { "target", int( l->target ) },
                                    { "required_layers", l->requiredLayers } } );
        }

        JSON cache = JSON::array();

        for( size_t i = 0; i < m_layerVisibilityCache.size(); ++i )
            if( m_layerVisibilityCache.test( i ) )
                cache.push_back( i );

        JSON dirty = JSON::array();
        JSON edited = JSON::array();

        for( int i = 0; i < KIGFX::TARGETS_NUMBER; ++i )
        {
            dirty.push_back( m_dirtyTargets[i] );
            edited.push_back( m_targetEdited[i] );
        }

        return JSON{ { "dirty_targets", dirty },
                     { "target_edited", edited },
                     { "camera_dirty_only", m_cameraDirtyOnly },
                     { "scale", bits( m_scale ) },
                     { "scale_read", m_scaleRead },
                     { "center", vector( m_center ) },
                     { "boundary", boxD( m_boundary ) },
                     { "min_scale", bits( m_minScale ) },
                     { "max_scale", bits( m_maxScale ) },
                     { "mirror_x", m_mirrorX },
                     { "mirror_y", m_mirrorY },
                     { "painter", writePainter( m_painter ) },
                     { "gal", writeGal( m_gal ) },
                     { "use_draw_priority", m_useDrawPriority },
                     { "reverse_draw_order", m_reverseDrawOrder },
                     { "next_draw_priority", m_nextDrawPriority },
                     { "has_pending_item_updates", m_hasPendingItemUpdates },
                     { "layer_caches_stale", m_layerCachesStale },
                     { "scene_layers_stale", m_sceneLayersStale },
                     { "lod_probe_layer", m_lodProbeLayer },
                     { "enable_order_modifier", m_enableOrderModifier },
                     { "layer_count", m_layers.size() },
                     { "ordered_layer_count", m_orderedLayers.size() },
                     { "ordered_first", m_orderedLayers.empty() ? JSON( nullptr )
                                                                : JSON( m_orderedLayers.front()->id ) },
                     { "ordered_last", m_orderedLayers.empty() ? JSON( nullptr )
                                                               : JSON( m_orderedLayers.back()->id ) },
                     { "top_layers", m_topLayers.size() },
                     { "layer_visibility_cache_size", m_layerVisibilityCache.size() },
                     { "layer_visibility_cache", cache },
                     { "layers", layers } };
    }

    // A step whose C++ evaluation dereferences the stand-in GAL (layerStateChanged and
    // MarkStaticDirty read m_gal->HasRetainedScene()) is undefined.
    void guardGal() const
    {
        if( m_gal )
            refuse( UNDEFINED );
    }

    // noteLodRead( aLayer ) indexes its vector of VIEW_MAX_LAYERS flags with m_lodProbeLayer.
    void guardLodRead( int aLayer ) const
    {
        if( m_lodProbeLayer >= 0 && aLayer >= 0 && aLayer < VIEW_MAX_LAYERS
            && m_lodProbeLayer >= VIEW_MAX_LAYERS )
        {
            refuse( UNDEFINED );
        }
    }

    JSON Step( const JSON& aStep, KIGFX::VIEW* aBase )
    {
        const JSON&       step = object( aStep );
        const std::string op = readOp( step );

        if( op == "get_gal" )
        {
            checkKeys( step, { "op" } );
            return writeGal( GetGAL() );
        }

        if( op == "set_painter" )
        {
            checkKeys( step, { "op", "painter" } );
            SetPainter( readPainter( step.at( "painter" ) ) );
            return nullptr;
        }

        if( op == "get_painter" )
        {
            checkKeys( step, { "op" } );
            return writePainter( GetPainter() );
        }

        if( op == "is_mirrored_x" )
        {
            checkKeys( step, { "op" } );
            return IsMirroredX();
        }

        if( op == "is_mirrored_y" )
        {
            checkKeys( step, { "op" } );
            return IsMirroredY();
        }

        if( op == "get_scale" )
        {
            checkKeys( step, { "op" } );
            return bits( GetScale() );
        }

        if( op == "set_boundary_d" )
        {
            checkKeys( step, { "op", "box" } );
            SetBoundary( readBoxD( step.at( "box" ) ) );
            return nullptr;
        }

        if( op == "set_boundary_i" )
        {
            checkKeys( step, { "op", "box" } );
            const BOX2I box = readBoxI( step.at( "box" ) );
            guardSum( box.GetX(), box.GetWidth() );
            guardSum( box.GetY(), box.GetHeight() );
            SetBoundary( box );
            return nullptr;
        }

        if( op == "get_boundary" )
        {
            checkKeys( step, { "op" } );
            return boxD( GetBoundary() );
        }

        if( op == "set_scale_limits" )
        {
            checkKeys( step, { "op", "maximum", "minimum" } );
            const double maximum = decodeBits( step.at( "maximum" ) );
            const double minimum = decodeBits( step.at( "minimum" ) );
            SetScaleLimits( maximum, minimum );
            return nullptr;
        }

        if( op == "get_center" )
        {
            checkKeys( step, { "op" } );
            return vector( GetCenter() );
        }

        if( op == "set_layer_visible" || op == "set_layer_diff" || op == "set_layer_has_negatives"
            || op == "set_layer_display_only" )
        {
            // The boolean argument is optional: its absence calls the default argument.
            allowKeys( step, { "op", "layer", "value" } );
            const int         key = readInt( field( step, "layer" ) );
            const bool        hasValue = step.contains( "value" );
            const bool        value = hasValue ? readBool( step.at( "value" ) ) : true;
            const VIEW_LAYER* l = layer( key );

            if( op == "set_layer_visible" )
            {
                if( l && l->visible != value )
                    guardGal();

                if( hasValue )
                    SetLayerVisible( key, value );
                else
                    SetLayerVisible( key );
            }
            else if( op == "set_layer_diff" )
            {
                if( l && l->diffLayer != value && l->target == KIGFX::TARGET_CACHED )
                    guardGal();

                if( hasValue )
                    SetLayerDiff( key, value );
                else
                    SetLayerDiff( key );
            }
            else if( op == "set_layer_has_negatives" )
            {
                if( l && l->hasNegatives != value )
                    guardGal();

                if( hasValue )
                    SetLayerHasNegatives( key, value );
                else
                    SetLayerHasNegatives( key );
            }
            else if( hasValue )
            {
                SetLayerDisplayOnly( key, value );
            }
            else
            {
                SetLayerDisplayOnly( key );
            }

            return nullptr;
        }

        if( op == "set_layer_target" )
        {
            checkKeys( step, { "op", "layer", "target" } );
            const int                  key = readInt( step.at( "layer" ) );
            const KIGFX::RENDER_TARGET target = readTarget( step.at( "target" ) );
            const VIEW_LAYER*          l = layer( key );

            if( l && l->target != target )
                guardGal();

            SetLayerTarget( key, target );
            return nullptr;
        }

        if( op == "is_layer_visible" || op == "is_layer_visible_cached" )
        {
            checkKeys( step, { "op", "layer" } );
            const int key = readInt( step.at( "layer" ) );
            guardLodRead( key );

            if( op == "is_layer_visible" )
                return IsLayerVisible( key );

            if( key < 0 || size_t( key ) >= m_layerVisibilityCache.size() )
                refuse( UNDEFINED );

            return IsLayerVisibleCached( key );
        }

        if( op == "is_dirty" )
        {
            checkKeys( step, { "op" } );
            return IsDirty();
        }

        if( op == "is_target_dirty" || op == "mark_target_dirty" || op == "mark_target_clean" )
        {
            checkKeys( step, { "op", "target" } );
            const int target = readInt( step.at( "target" ) );

            if( target < 0 )
                refuse( UNDEFINED );

            if( op == "is_target_dirty" )
                return IsTargetDirty( target );

            if( op == "mark_target_dirty" )
                MarkTargetDirty( target );
            else
                markTargetClean( target );

            return nullptr;
        }

        if( op == "mark_geometry_dirty" )
        {
            checkKeys( step, { "op" } );
            guardGal();
            MarkGeometryDirty();
            return nullptr;
        }

        if( op == "is_cached" )
        {
            checkKeys( step, { "op", "layer" } );
            return IsCached( readInt( step.at( "layer" ) ) );
        }

        if( op == "mark_dirty" )
        {
            checkKeys( step, { "op" } );
            MarkDirty();
            return nullptr;
        }

        if( op == "mark_viewport_dirty" )
        {
            checkKeys( step, { "op" } );
            MarkViewportDirty();
            return nullptr;
        }

        if( op == "mark_clean" )
        {
            checkKeys( step, { "op" } );
            MarkClean();
            return nullptr;
        }

        if( op == "is_camera_dirty_only" )
        {
            checkKeys( step, { "op" } );
            return IsCameraDirtyOnly();
        }

        if( op == "has_pending_item_updates" )
        {
            checkKeys( step, { "op" } );
            return HasPendingItemUpdates();
        }

        if( op == "is_using_draw_priority" )
        {
            checkKeys( step, { "op" } );
            return IsUsingDrawPriority();
        }

        if( op == "use_draw_priority" || op == "reverse_draw_order" )
        {
            checkKeys( step, { "op", "flag" } );
            const bool flag = readBool( step.at( "flag" ) );

            if( op == "use_draw_priority" )
                UseDrawPriority( flag );
            else
                ReverseDrawOrder( flag );

            return nullptr;
        }

        if( op == "compare_rendering_order" || op == "layer_less" )
        {
            checkKeys( step, { "op", "i", "j" } );
            VIEW_LAYER* i = layer( readInt( step.at( "i" ) ) );
            VIEW_LAYER* j = layer( readInt( step.at( "j" ) ) );

            if( !i || !j )
                refuse( "invalid layer" );

            if( op == "compare_rendering_order" )
                return compareRenderingOrder( i, j );

            return *i < *j;
        }

        if( op == "item_view_get_lod" || op == "item_view_draw" )
        {
            checkKeys( step, { "op", "layer" } );
            const int         key = readInt( step.at( "layer" ) );
            TEST_ITEM         item;
            KIGFX::VIEW_ITEM* base = &item;

            if( op == "item_view_get_lod" )
                return bits( base->ViewGetLOD( key, aBase ) );

            base->ViewDraw( key, aBase );
            return nullptr;
        }

        refuse( "unknown operation" );
    }

private:
    static void readFlags( const JSON& aValue, bool* aFlags )
    {
        const JSON& flags = array( aValue );

        if( flags.size() != size_t( KIGFX::TARGETS_NUMBER ) )
            refuse( "expected four flags" );

        for( int i = 0; i < KIGFX::TARGETS_NUMBER; ++i )
            aFlags[i] = readBool( flags[i] );
    }
};


const JSON& readReport( const JSON& aValue )
{
    const JSON& report = array( aValue );

    if( report.size() > LIMIT )
        refuse( "too many layers" );

    for( const JSON& raw : report )
        readInt( raw );

    return report;
}


JSON runView( const JSON& aInput )
{
    checkKeys( aInput, { "op", "state", "steps", "report" } );
    const JSON& report = readReport( aInput.at( "report" ) );
    JSON        calls = JSON::array();
    JSON        out = JSON::array();
    auto        view = std::make_unique<PROBE_VIEW>();
    view->ApplyState( aInput.at( "state" ) );

    {
        ASSERTION_SCOPE scope( calls );
        size_t          index = 0;

        for( const JSON& step : readSteps( aInput.at( "steps" ) ) )
        {
            g_step = index++;
            out.push_back( view->Step( step, view.get() ) );
        }
    }

    ASSERTION_SCOPE::Check();
    return JSON{ { "steps", out }, { "assertions", calls }, { "view", view->Snapshot( report ) } };
}


// ---------------------------------------------------------------------------------------------
// VC_SETTINGS and VIEW_CONTROLS.

const char* dragName( MOUSE_DRAG_ACTION aAction )
{
    switch( aAction )
    {
    case MOUSE_DRAG_ACTION::DRAG_ANY: return "DRAG_ANY";
    case MOUSE_DRAG_ACTION::DRAG_SELECTED: return "DRAG_SELECTED";
    case MOUSE_DRAG_ACTION::SELECT: return "SELECT";
    case MOUSE_DRAG_ACTION::ZOOM: return "ZOOM";
    case MOUSE_DRAG_ACTION::PAN: return "PAN";
    case MOUSE_DRAG_ACTION::NONE: return "NONE";
    }

    throw std::runtime_error( "MOUSE_DRAG_ACTION outside its enumerators" );
}


MOUSE_DRAG_ACTION readDrag( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected drag action" );

    const std::string name = aValue.get<std::string>();

    for( MOUSE_DRAG_ACTION action : { MOUSE_DRAG_ACTION::DRAG_ANY, MOUSE_DRAG_ACTION::DRAG_SELECTED,
                                      MOUSE_DRAG_ACTION::SELECT, MOUSE_DRAG_ACTION::ZOOM,
                                      MOUSE_DRAG_ACTION::PAN, MOUSE_DRAG_ACTION::NONE } )
    {
        if( name == dragName( action ) )
            return action;
    }

    refuse( "expected drag action" );
}


JSON settings( const KIGFX::VC_SETTINGS& s )
{
    return JSON{ { "show_cursor", s.m_showCursor },
                 { "forced_position", vector( s.m_forcedPosition ) },
                 { "force_cursor_position", s.m_forceCursorPosition },
                 { "cursor_captured", s.m_cursorCaptured },
                 { "snapping_enabled", s.m_snappingEnabled },
                 { "grab_mouse", s.m_grabMouse },
                 { "focus_follow_sch_pcb", s.m_focusFollowSchPcb },
                 { "auto_pan_enabled", s.m_autoPanEnabled },
                 { "auto_pan_setting_enabled", s.m_autoPanSettingEnabled },
                 { "auto_pan_margin", bits32( s.m_autoPanMargin ) },
                 { "auto_pan_speed", bits32( s.m_autoPanSpeed ) },
                 { "auto_pan_acceleration", bits32( s.m_autoPanAcceleration ) },
                 { "warp_cursor", s.m_warpCursor },
                 { "horizontal_pan", s.m_horizontalPan },
                 { "zoom_acceleration", s.m_zoomAcceleration },
                 { "zoom_speed", s.m_zoomSpeed },
                 { "zoom_speed_auto", s.m_zoomSpeedAuto },
                 { "scroll_modifier_zoom", s.m_scrollModifierZoom },
                 { "scroll_modifier_pan_h", s.m_scrollModifierPanH },
                 { "scroll_modifier_pan_v", s.m_scrollModifierPanV },
                 { "motion_pan_modifier", s.m_motionPanModifier },
                 { "drag_left", dragName( s.m_dragLeft ) },
                 { "drag_middle", dragName( s.m_dragMiddle ) },
                 { "drag_right", dragName( s.m_dragRight ) },
                 { "last_keyboard_cursor_position_valid", s.m_lastKeyboardCursorPositionValid },
                 { "last_keyboard_cursor_command", s.m_lastKeyboardCursorCommand },
                 { "last_keyboard_cursor_position", vector( s.m_lastKeyboardCursorPosition ) },
                 { "scroll_reverse_zoom", s.m_scrollReverseZoom },
                 { "scroll_reverse_pan_h", s.m_scrollReversePanH } };
}


// Every public member assigned, in declaration order.
void readSettings( const JSON& aValue, KIGFX::VC_SETTINGS& s )
{
    const JSON& v = object( aValue );
    checkKeys( v, { "show_cursor", "forced_position", "force_cursor_position", "cursor_captured",
                    "snapping_enabled", "grab_mouse", "focus_follow_sch_pcb", "auto_pan_enabled",
                    "auto_pan_setting_enabled", "auto_pan_margin", "auto_pan_speed",
                    "auto_pan_acceleration", "warp_cursor", "horizontal_pan",
                    "zoom_acceleration", "zoom_speed", "zoom_speed_auto",
                    "scroll_modifier_zoom", "scroll_modifier_pan_h", "scroll_modifier_pan_v",
                    "motion_pan_modifier", "drag_left", "drag_middle", "drag_right",
                    "last_keyboard_cursor_position_valid", "last_keyboard_cursor_command",
                    "last_keyboard_cursor_position", "scroll_reverse_zoom",
                    "scroll_reverse_pan_h" } );
    s.m_showCursor = readBool( v.at( "show_cursor" ) );
    s.m_forcedPosition = readVector( v.at( "forced_position" ) );
    s.m_forceCursorPosition = readBool( v.at( "force_cursor_position" ) );
    s.m_cursorCaptured = readBool( v.at( "cursor_captured" ) );
    s.m_snappingEnabled = readBool( v.at( "snapping_enabled" ) );
    s.m_grabMouse = readBool( v.at( "grab_mouse" ) );
    s.m_focusFollowSchPcb = readBool( v.at( "focus_follow_sch_pcb" ) );
    s.m_autoPanEnabled = readBool( v.at( "auto_pan_enabled" ) );
    s.m_autoPanSettingEnabled = readBool( v.at( "auto_pan_setting_enabled" ) );
    s.m_autoPanMargin = decodeBits32( v.at( "auto_pan_margin" ) );
    s.m_autoPanSpeed = decodeBits32( v.at( "auto_pan_speed" ) );
    s.m_autoPanAcceleration = decodeBits32( v.at( "auto_pan_acceleration" ) );
    s.m_warpCursor = readBool( v.at( "warp_cursor" ) );
    s.m_horizontalPan = readBool( v.at( "horizontal_pan" ) );
    s.m_zoomAcceleration = readBool( v.at( "zoom_acceleration" ) );
    s.m_zoomSpeed = readInt( v.at( "zoom_speed" ) );
    s.m_zoomSpeedAuto = readBool( v.at( "zoom_speed_auto" ) );
    s.m_scrollModifierZoom = readInt( v.at( "scroll_modifier_zoom" ) );
    s.m_scrollModifierPanH = readInt( v.at( "scroll_modifier_pan_h" ) );
    s.m_scrollModifierPanV = readInt( v.at( "scroll_modifier_pan_v" ) );
    s.m_motionPanModifier = readInt( v.at( "motion_pan_modifier" ) );
    s.m_dragLeft = readDrag( v.at( "drag_left" ) );
    s.m_dragMiddle = readDrag( v.at( "drag_middle" ) );
    s.m_dragRight = readDrag( v.at( "drag_right" ) );
    s.m_lastKeyboardCursorPositionValid = readBool( v.at( "last_keyboard_cursor_position_valid" ) );
    // long is int64_t on the oracle's LP64 target.
    s.m_lastKeyboardCursorCommand = readInt64( v.at( "last_keyboard_cursor_command" ) );
    s.m_lastKeyboardCursorPosition = readVector( v.at( "last_keyboard_cursor_position" ) );
    s.m_scrollReverseZoom = readBool( v.at( "scroll_reverse_zoom" ) );
    s.m_scrollReversePanH = readBool( v.at( "scroll_reverse_pan_h" ) );
}


/// A VIEW_CONTROLS subclass that implements only the pure virtuals. Its GetCursorPosition( bool )
/// reports the argument it was called with (+1 or -1 in x), so the inline GetCursorPosition()
/// shows which flag it passes; the others are never called.
class TEST_CONTROLS : public KIGFX::VIEW_CONTROLS
{
public:
    using VIEW_CONTROLS::VIEW_CONTROLS;

    void PinCursorInsideNonAutoscrollArea( bool ) override { unexpected(); }
    VECTOR2D GetMousePosition( bool ) const override { unexpected(); }
    VECTOR2D GetRawCursorPosition( bool ) const override { unexpected(); }

    VECTOR2D GetCursorPosition( bool aEnableSnapping ) const override
    {
        return VECTOR2D( aEnableSnapping ? 1.0 : -1.0, 0.0 );
    }

    void SetCursorPosition( const VECTOR2D&, bool, bool, long ) override { unexpected(); }
    void SetCrossHairCursorPosition( const VECTOR2D&, bool ) override { unexpected(); }
    void WarpMouseCursor( const VECTOR2D&, bool, bool ) override { unexpected(); }
    void CenterOnCursor() override { unexpected(); }

    using VIEW_CONTROLS::GetCursorPosition;

    KIGFX::VC_SETTINGS& Settings() { return m_settings; }
    bool                CursorWarped() const { return m_cursorWarped; }
    const KIGFX::VIEW*  View() const { return m_view; }

private:
    [[noreturn]] static void unexpected()
    {
        throw std::runtime_error( "unexpected VIEW_CONTROLS pure virtual call" );
    }
};


JSON controlsState( TEST_CONTROLS& aControls )
{
    return JSON{ { "view", aControls.View() ? JSON( "non-null" ) : JSON( nullptr ) },
                 { "cursor_warped", aControls.CursorWarped() },
                 { "settings", settings( aControls.Settings() ) } };
}


JSON runControls( const JSON& aInput )
{
    checkKeys( aInput, { "op", "view", "settings", "steps" } );
    const bool                  withView = readBool( aInput.at( "view" ) );
    std::unique_ptr<PROBE_VIEW> view = withView ? std::make_unique<PROBE_VIEW>() : nullptr;
    auto                        controls = std::make_unique<TEST_CONTROLS>( view.get() );

    if( !aInput.at( "settings" ).is_null() )
        readSettings( aInput.at( "settings" ), controls->Settings() );

    KIGFX::VIEW_CONTROLS* base = controls.get();
    JSON                  out = JSON::array();
    bool                  destroyed = false;

    for( const JSON& rawStep : readSteps( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( destroyed )
            refuse( "controls destroyed" );

        if( op == "set_grab_mouse" || op == "set_auto_pan" || op == "enable_auto_pan"
            || op == "capture_cursor" || op == "enable_cursor_warping" )
        {
            checkKeys( step, { "op", "enabled" } );
            const bool enabled = readBool( step.at( "enabled" ) );

            if( op == "set_grab_mouse" )
                base->SetGrabMouse( enabled );
            else if( op == "set_auto_pan" )
                base->SetAutoPan( enabled );
            else if( op == "enable_auto_pan" )
                base->EnableAutoPan( enabled );
            else if( op == "capture_cursor" )
                base->CaptureCursor( enabled );
            else
                base->EnableCursorWarping( enabled );

            out.push_back( nullptr );
        }
        else if( op == "set_auto_pan_speed" || op == "set_auto_pan_acceleration"
                 || op == "set_auto_pan_margin" )
        {
            checkKeys( step, { "op", "value" } );
            const float value = decodeBits32( step.at( "value" ) );

            if( op == "set_auto_pan_speed" )
                base->SetAutoPanSpeed( value );
            else if( op == "set_auto_pan_acceleration" )
                base->SetAutoPanAcceleration( value );
            else
                base->SetAutoPanMargin( value );

            out.push_back( nullptr );
        }
        else if( op == "force_cursor_position" )
        {
            // The position is optional: its absence calls the default argument.
            allowKeys( step, { "op", "enabled", "position" } );
            const bool enabled = readBool( field( step, "enabled" ) );

            if( step.contains( "position" ) )
                base->ForceCursorPosition( enabled, readVector( step.at( "position" ) ) );
            else
                base->ForceCursorPosition( enabled );

            out.push_back( nullptr );
        }
        else if( op == "get_cursor_position" )
        {
            checkKeys( step, { "op" } );
            out.push_back( vector( base->GetCursorPosition() ) );
        }
        else if( op == "is_cursor_warping_enabled" )
        {
            checkKeys( step, { "op" } );
            out.push_back( base->IsCursorWarpingEnabled() );
        }
        else if( op == "get_settings" )
        {
            checkKeys( step, { "op" } );
            out.push_back( settings( base->GetSettings() ) );
        }
        else if( op == "load_settings" )
        {
            checkKeys( step, { "op" } );
            base->LoadSettings();
            out.push_back( nullptr );
        }
        else if( op == "destroy" )
        {
            checkKeys( step, { "op" } );
            // The virtual destructor through the base pointer.
            delete static_cast<KIGFX::VIEW_CONTROLS*>( controls.release() );
            destroyed = true;
            out.push_back( nullptr );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "steps", out }, { "controls", destroyed ? JSON( nullptr ) : controlsState( *controls ) } };
}


JSON run( const JSON& aInput )
{
    const JSON&       input = object( aInput );
    const std::string op = readOp( input );

    if( op == "constants" )
    {
        checkKeys( input, { "op" } );
        return PROBE_VIEW::Constants();
    }

    if( op == "construct" )
    {
        checkKeys( input, { "op", "report" } );
        const JSON& report = readReport( input.at( "report" ) );
        auto        view = std::make_unique<PROBE_VIEW>();
        return JSON{ { "view", view->Snapshot( report ) } };
    }

    if( op == "view" )
        return runView( input );

    if( op == "vc_settings" )
    {
        checkKeys( input, { "op" } );
        KIGFX::VC_SETTINGS s;
        return JSON{ { "settings", settings( s ) } };
    }

    if( op == "controls" )
        return runControls( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterViewP001( REGISTRY& aRegistry )
{
    aRegistry.Add( VIEW_UNIT, "view/view.h", run );
}
} // namespace oracle

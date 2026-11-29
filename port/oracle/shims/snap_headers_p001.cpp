// SPDX-License-Identifier: GPL-3.0-or-later
// The pinned libs/snap headers snap/snap_resolver.h and snap/snap_inference.h, compiled
// unchanged: their constants and enumerators, the defaulted SNAP_STABLE_ID::operator== (and the
// C++20 rewritten !=), the default member initializers of every header type under value and
// default initialization and under aggregate initialization from leading members, and the
// lambda that initializes SNAP_RESOLVER::m_clock.
//
// Every other snap function is declared by the headers and defined in snap_resolver.cpp or
// snap_inference.cpp (libs.snap.application.ui.p001); none is called here, and none of the
// header bodies calls one. The private members of SNAP_RESOLVER and SNAP_INFERENCE_PROVIDER are
// read through explicit member-pointer instantiation ([temp.spec.general]/6).
//
// The adapter decodes integers exactly and encodes every observable member (doubles as their
// IEEE bits); it never computes a reply itself. A BOX2I member is built with the pinned
// BOX2I( aPos, aSize ) constructor, whose range check and Normalize are undefined only where an
// int64_t sum, difference or negation overflows; the adapter refuses exactly those boxes.
#include "registry.h"
#include <snap/snap_inference.h>
#include <snap/snap_resolver.h>
#include <bit>
#include <chrono>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* SNAP_HEADERS_UNIT = "libs.snap.include.snap.application.pure.p001";

static_assert( std::is_same_v<SNAP_RESOLVER::CLOCK::duration, std::chrono::nanoseconds>
                       && sizeof( std::chrono::nanoseconds::rep ) == 8,
               "the deadline is encoded as int64 nanoseconds" );


// ---- private member access ([temp.spec.general]/6) -----------------------------------

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

#define SNAP_PRIVATE( TAG, CLASS, MEMBER_TYPE, MEMBER )                                          \
    struct TAG                                                                                   \
    {                                                                                            \
        using TYPE = MEMBER_TYPE CLASS::*;                                                       \
        friend TYPE Get( TAG );                                                                  \
    };                                                                                           \
    template struct ACCESS<TAG, &CLASS::MEMBER>;

SNAP_PRIVATE( CANDIDATES_TAG, SNAP_RESOLVER, std::vector<SNAP_CANDIDATE>, m_candidates )
SNAP_PRIVATE( RETAINED_TAG, SNAP_RESOLVER, std::optional<SNAP_STABLE_ID>, m_retainedCandidate )
SNAP_PRIVATE( STICKY_TAG, SNAP_RESOLVER, std::vector<SNAP_STABLE_ID>, m_stickyCandidates )
SNAP_PRIVATE( HYSTERESIS_TAG, SNAP_RESOLVER, double, m_rankingHysteresis )
SNAP_PRIVATE( FEASIBILITY_TAG, SNAP_RESOLVER, SNAP_RESOLVER::FEASIBILITY_CALLBACK,
              m_feasibilityCallback )
SNAP_PRIVATE( TRACE_TAG, SNAP_RESOLVER, SNAP_RESOLVER::TRACE_CALLBACK, m_traceCallback )
SNAP_PRIVATE( CLOCK_TAG, SNAP_RESOLVER, SNAP_RESOLVER::CLOCK_CALLBACK, m_clock )
SNAP_PRIVATE( DEADLINE_TAG, SNAP_RESOLVER, SNAP_RESOLVER::CLOCK::duration, m_deadline )
SNAP_PRIVATE( PATHS_TAG, SNAP_INFERENCE_PROVIDER, std::vector<SNAP_OBJECT_PATH>, m_paths )
SNAP_PRIVATE( BOUNDS_TAG, SNAP_INFERENCE_PROVIDER, std::vector<SNAP_OBJECT_BOUNDS>, m_bounds )
SNAP_PRIVATE( ALIGNMENT_TAG, SNAP_INFERENCE_PROVIDER, std::vector<SNAP_ALIGNMENT_POINT>,
              m_alignmentPoints )
SNAP_PRIVATE( EXTENSIONS_TAG, SNAP_INFERENCE_PROVIDER, std::vector<SNAP_STABLE_ID>,
              m_activeExtensions )

#undef SNAP_PRIVATE


// ---- decoding ------------------------------------------------------------------------

[[noreturn]] void fail( const char* aMessage )
{
    throw std::invalid_argument( aMessage );
}


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        fail( "expected object" );
    if( aInput.size() != aFields.size() )
        fail( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            fail( "unexpected or missing field" );
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > INT_MAX )
        || aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX )
        fail( "integer out of range" );
    return aValue.get<int>();
}


int64_t readInt64( const JSON& aValue )
{
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
        fail( "integer out of range" );
    return aValue.get<int64_t>();
}


bool readBool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        fail( "expected boolean" );
    return aValue.get<bool>();
}


void checkPair( const JSON& aValue, const char* aMessage )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        fail( aMessage );
}


VECTOR2I readPoint( const JSON& aValue )
{
    checkPair( aValue, "expected point" );
    const int x = readInt( aValue[0] );
    const int y = readInt( aValue[1] );
    return VECTOR2I( x, y );
}


SNAP_TARGET_ID readTarget( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 16 )
        fail( "expected target" );

    SNAP_TARGET_ID target{};

    for( size_t i = 0; i < 16; ++i )
    {
        const JSON& item = aValue[i];

        if( !item.is_number_unsigned() || item.get<uint64_t>() > 255 )
            fail( "byte out of range" );

        target[i] = static_cast<uint8_t>( item.get<uint64_t>() );
    }

    return target;
}


std::optional<SNAP_TARGET_ID> readOptTarget( const JSON& aValue )
{
    if( aValue.is_null() )
        return std::nullopt;
    return readTarget( aValue );
}


SNAP_STABLE_ID readId( const JSON& aValue )
{
    checkKeys( aValue, { "kind", "target", "feature_index", "solution_branch" } );
    SNAP_STABLE_ID id;
    id.kind = static_cast<SNAP_ID_KIND>( readInt( aValue.at( "kind" ) ) );
    id.target = readTarget( aValue.at( "target" ) );
    id.featureIndex = readInt( aValue.at( "feature_index" ) );
    id.solutionBranch = readInt( aValue.at( "solution_branch" ) );
    return id;
}


bool addOverflows( int64_t aA, int64_t aB )
{
    int64_t sum;
    return __builtin_add_overflow( aA, aB, &sum );
}


bool subOverflows( int64_t aA, int64_t aB )
{
    int64_t difference;
    return __builtin_sub_overflow( aA, aB, &difference );
}


// BOX2I( aPos, aSize ): the range check adds ecoord_type( m_Pos ) and m_Size per axis; Normalize
// negates a negative size and subtracts it from the position, in int64_t, y before x.
BOX2I readBoxMembers( const JSON& aValue )
{
    const VECTOR2I pos = readPoint( aValue.at( "pos" ) );
    const JSON&    size = aValue.at( "size" );
    checkPair( size, "expected size" );
    const int64_t w = readInt64( size[0] );
    const int64_t h = readInt64( size[1] );
    bool          undefined = addOverflows( pos.x, w ) || addOverflows( pos.y, h );
    const std::pair<int64_t, int64_t> axes[] = { { pos.y, h }, { pos.x, w } };

    for( const auto& [p, s] : axes )
    {
        if( s < 0 && ( s == INT64_MIN || subOverflows( p, -s ) ) )
            undefined = true;
    }

    if( undefined )
        fail( "undefined box operation" );

    return BOX2I( pos, VECTOR2L( w, h ) );
}


BOX2I readBox( const JSON& aValue )
{
    checkKeys( aValue, { "pos", "size" } );
    return readBoxMembers( aValue );
}


SEG readSegMembers( const JSON& aValue )
{
    checkKeys( aValue, { "type", "a", "b" } );
    const VECTOR2I a = readPoint( aValue.at( "a" ) );
    const VECTOR2I b = readPoint( aValue.at( "b" ) );
    return SEG( a, b );
}


INTERSECTABLE_GEOM readGeometry( const JSON& aValue )
{
    if( !aValue.is_object() )
        fail( "expected object" );

    const std::string type = readText( aValue, "type" );

    if( type == "LINE" )
        return LINE( readSegMembers( aValue ) );
    if( type == "HALF_LINE" )
        return HALF_LINE( readSegMembers( aValue ) );
    if( type == "SEG" )
        return readSegMembers( aValue );
    if( type == "BOX2I" )
    {
        checkKeys( aValue, { "type", "pos", "size" } );
        return readBoxMembers( aValue );
    }

    fail( "unknown geometry" );
}


// ---- encoding ------------------------------------------------------------------------

JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


JSON point( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON pointD( const VECTOR2D& aValue )
{
    return JSON::array( { bits( aValue.x ), bits( aValue.y ) } );
}


template <typename T, typename F>
JSON opt( const std::optional<T>& aValue, F aEncode )
{
    return aValue ? aEncode( *aValue ) : JSON();
}


template <typename T, typename F>
JSON list( const std::vector<T>& aValues, F aEncode )
{
    JSON result = JSON::array();

    for( const T& value : aValues )
        result.push_back( aEncode( value ) );

    return result;
}


JSON target( const SNAP_TARGET_ID& aTarget )
{
    JSON result = JSON::array();

    for( uint8_t byte : aTarget )
        result.push_back( byte );

    return result;
}


JSON id( const SNAP_STABLE_ID& aId )
{
    return JSON{ { "kind", static_cast<int>( aId.kind ) },
                 { "target", target( aId.target ) },
                 { "feature_index", aId.featureIndex },
                 { "solution_branch", aId.solutionBranch } };
}


JSON box( const BOX2I& aBox )
{
    const VECTOR2L size = aBox.GetSize();
    return JSON{ { "pos", point( aBox.GetPosition() ) },
                 { "size", JSON::array( { size.x, size.y } ) },
                 { "init", aBox.IsValid() } };
}


JSON seg( const SEG& aSeg )
{
    return JSON{ { "a", point( aSeg.A ) }, { "b", point( aSeg.B ) }, { "index", aSeg.Index() } };
}


// The alternative index of INTERSECTABLE_GEOM and the members of the alternatives the adapter
// constructs.
JSON geometry( const INTERSECTABLE_GEOM& aGeometry )
{
    JSON result{ { "alternative", aGeometry.index() } };

    if( const LINE* line = std::get_if<LINE>( &aGeometry ) )
        result["seg"] = seg( line->GetContainedSeg() );
    else if( const HALF_LINE* halfLine = std::get_if<HALF_LINE>( &aGeometry ) )
        result["seg"] = seg( halfLine->GetContainedSeg() );
    else if( const SEG* segment = std::get_if<SEG>( &aGeometry ) )
        result["seg"] = seg( *segment );
    else if( const BOX2I* bounds = std::get_if<BOX2I>( &aGeometry ) )
        result["box"] = box( *bounds );

    return result;
}


JSON guide( const SNAP_GUIDE& aGuide )
{
    return JSON{ { "start", point( aGuide.start ) },
                 { "end", point( aGuide.end ) },
                 { "style", static_cast<int>( aGuide.style ) } };
}


JSON preference( const SNAP_REFERENCE_PREFERENCE& aPreference )
{
    return JSON{ { "kind", static_cast<int>( aPreference.kind ) },
                 { "horizontal_feature", aPreference.horizontalFeature },
                 { "vertical_feature", aPreference.verticalFeature } };
}


JSON context( const SNAP_SOURCE_CONTEXT& aContext )
{
    return JSON{ { "profile", static_cast<int>( aContext.profile ) },
                 { "source_point", point( aContext.sourcePoint ) },
                 { "stationary_source_leg", opt( aContext.stationarySourceLeg, point ) },
                 { "moving_features", list( aContext.movingFeatures, id ) },
                 { "stationary_self_features", list( aContext.stationarySelfFeatures, id ) },
                 { "moving_item", opt( aContext.movingItem, id ) },
                 { "moving_bounds", opt( aContext.movingBounds, box ) },
                 { "moving_reference_point", opt( aContext.movingReferencePoint, point ) },
                 { "reference_preference", preference( aContext.referencePreference ) } };
}


JSON candidate( const SNAP_CANDIDATE& aCandidate )
{
    return JSON{ { "id", id( aCandidate.id ) },
                 { "priority", static_cast<int>( aCandidate.priority ) },
                 { "subtype", static_cast<int>( aCandidate.subtype ) },
                 { "relation", static_cast<int>( aCandidate.relation ) },
                 { "origin", pointD( aCandidate.origin ) },
                 { "direction", pointD( aCandidate.direction ) },
                 { "normalized_screen_residual", bits( aCandidate.normalizedScreenResidual ) },
                 { "reference_affinity", aCandidate.referenceAffinity },
                 { "consumed_dof", aCandidate.consumedDof },
                 { "finite", aCandidate.finite },
                 { "domain_start", bits( aCandidate.domainStart ) },
                 { "domain_end", bits( aCandidate.domainEnd ) },
                 { "guides", list( aCandidate.guides, guide ) },
                 { "manifold", opt( aCandidate.manifold, geometry ) } };
}


JSON result( const SNAP_RESULT& aResult )
{
    return JSON{ { "status", static_cast<int>( aResult.status ) },
                 { "accepted", list( aResult.accepted, id ) },
                 { "position", point( aResult.position ) },
                 { "remaining_dof", aResult.remainingDof },
                 { "quantized_residuals", list( aResult.quantizedResiduals, bits ) },
                 { "guides", list( aResult.guides, guide ) } };
}


JSON resolver( const SNAP_RESOLVER& aResolver )
{
    return JSON{ { "candidates", list( aResolver.*Get( CANDIDATES_TAG() ), candidate ) },
                 { "retained_candidate", opt( aResolver.*Get( RETAINED_TAG() ), id ) },
                 { "sticky_candidates", list( aResolver.*Get( STICKY_TAG() ), id ) },
                 { "ranking_hysteresis", bits( aResolver.*Get( HYSTERESIS_TAG() ) ) },
                 { "feasibility_callback",
                   static_cast<bool>( aResolver.*Get( FEASIBILITY_TAG() ) ) },
                 { "trace_callback", static_cast<bool>( aResolver.*Get( TRACE_TAG() ) ) },
                 { "clock", static_cast<bool>( aResolver.*Get( CLOCK_TAG() ) ) },
                 { "deadline_ns", ( aResolver.*Get( DEADLINE_TAG() ) ).count() } };
}


JSON bounds( const SNAP_OBJECT_BOUNDS& aBounds )
{
    return JSON{ { "id", id( aBounds.id ) },
                 { "bounds", box( aBounds.bounds ) },
                 { "parent", opt( aBounds.parent, target ) } };
}


JSON alignment( const SNAP_ALIGNMENT_POINT& aPoint )
{
    return JSON{ { "id", id( aPoint.id ) },
                 { "position", point( aPoint.position ) },
                 { "parent", opt( aPoint.parent, target ) } };
}


JSON path( const SNAP_OBJECT_PATH& aPath )
{
    return JSON{ { "id", id( aPath.id ) },
                 { "geometry", geometry( aPath.geometry ) },
                 { "intrinsic", aPath.intrinsic },
                 { "active_extension", aPath.activeExtension } };
}


JSON provider( const SNAP_INFERENCE_PROVIDER& aProvider )
{
    return JSON{ { "paths", list( aProvider.*Get( PATHS_TAG() ), path ) },
                 { "bounds", list( aProvider.*Get( BOUNDS_TAG() ), bounds ) },
                 { "alignment_points", list( aProvider.*Get( ALIGNMENT_TAG() ), alignment ) },
                 { "active_extensions", list( aProvider.*Get( EXTENSIONS_TAG() ), id ) } };
}


#define ENUMERATOR( ENUM, NAME ) { #NAME, static_cast<int>( ENUM::NAME ) }

JSON constants()
{
    JSON enums;
    enums["SNAP_EDITOR_PROFILE"] = JSON{ ENUMERATOR( SNAP_EDITOR_PROFILE, POINT_EDIT ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, CONSTRAINED_MOVE ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, DRAW ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, RIGID_PLACEMENT ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, PICKER ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, VIEWER ),
                                         ENUMERATOR( SNAP_EDITOR_PROFILE, MEASUREMENT ) };
    enums["SNAP_PRIORITY_TIER"] = JSON{ ENUMERATOR( SNAP_PRIORITY_TIER, AUTHORED_INTRINSIC ),
                                        ENUMERATOR( SNAP_PRIORITY_TIER, ANGLE ),
                                        ENUMERATOR( SNAP_PRIORITY_TIER, OBJECT ),
                                        ENUMERATOR( SNAP_PRIORITY_TIER, GRID ),
                                        ENUMERATOR( SNAP_PRIORITY_TIER, CURSOR ) };
    enums["SNAP_CANDIDATE_SUBTYPE"] = JSON{ ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, INTRINSIC_ANCHOR ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, CONSTRUCTED_POINT ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, INTERSECTION ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, TANGENT_NORMAL ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, BBOX_LAYOUT ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, FINITE_MANIFOLD ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, ACTIVE_EXTENSION ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, ANGLE_BRANCH ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, GRID_AXIS ),
                                            ENUMERATOR( SNAP_CANDIDATE_SUBTYPE, CURSOR ) };
    enums["SNAP_RELATION"] = JSON{ ENUMERATOR( SNAP_RELATION, COINCIDENCE ),
                                   ENUMERATOR( SNAP_RELATION, X_COORDINATE ),
                                   ENUMERATOR( SNAP_RELATION, Y_COORDINATE ),
                                   ENUMERATOR( SNAP_RELATION, POINT_ON_LINE ),
                                   ENUMERATOR( SNAP_RELATION, POINT_ON_RAY ),
                                   ENUMERATOR( SNAP_RELATION, POINT_ON_SEGMENT ),
                                   ENUMERATOR( SNAP_RELATION, POINT_ON_CIRCLE ),
                                   ENUMERATOR( SNAP_RELATION, POINT_ON_ARC ),
                                   ENUMERATOR( SNAP_RELATION, ANGLE ),
                                   ENUMERATOR( SNAP_RELATION, TANGENT ),
                                   ENUMERATOR( SNAP_RELATION, NORMAL ),
                                   ENUMERATOR( SNAP_RELATION, BBOX_ALIGNMENT ),
                                   ENUMERATOR( SNAP_RELATION, BBOX_EQUAL_GAP ),
                                   ENUMERATOR( SNAP_RELATION, GRID_X ),
                                   ENUMERATOR( SNAP_RELATION, GRID_Y ) };
    enums["SNAP_RESULT_STATUS"] = JSON{ ENUMERATOR( SNAP_RESULT_STATUS, SUCCESS ),
                                        ENUMERATOR( SNAP_RESULT_STATUS, BASE_CONFLICT ),
                                        ENUMERATOR( SNAP_RESULT_STATUS, INCOMPATIBLE ),
                                        ENUMERATOR( SNAP_RESULT_STATUS, NONCONVERGENT ),
                                        ENUMERATOR( SNAP_RESULT_STATUS, INVALID_GEOMETRY ),
                                        ENUMERATOR( SNAP_RESULT_STATUS, BUDGET_EXHAUSTED ) };
    enums["SNAP_ID_KIND"] = JSON{ ENUMERATOR( SNAP_ID_KIND, ITEM_GEOMETRY ),
                                  ENUMERATOR( SNAP_ID_KIND, INTRINSIC_ANCHOR ),
                                  ENUMERATOR( SNAP_ID_KIND, CONSTRUCTED_ANCHOR ),
                                  ENUMERATOR( SNAP_ID_KIND, SELF_SEGMENT ),
                                  ENUMERATOR( SNAP_ID_KIND, SELF_ENDPOINT ),
                                  ENUMERATOR( SNAP_ID_KIND, SELF_POINT ),
                                  ENUMERATOR( SNAP_ID_KIND, CONSTRUCTION ),
                                  ENUMERATOR( SNAP_ID_KIND, INTERSECTION ),
                                  ENUMERATOR( SNAP_ID_KIND, TANGENT ),
                                  ENUMERATOR( SNAP_ID_KIND, NORMAL ),
                                  ENUMERATOR( SNAP_ID_KIND, ANGLE_BRANCH ),
                                  ENUMERATOR( SNAP_ID_KIND, BOUNDS_X ),
                                  ENUMERATOR( SNAP_ID_KIND, BOUNDS_Y ),
                                  ENUMERATOR( SNAP_ID_KIND, ANCHOR_POINT_X ),
                                  ENUMERATOR( SNAP_ID_KIND, ANCHOR_POINT_Y ),
                                  ENUMERATOR( SNAP_ID_KIND, EQUAL_GAP_X ),
                                  ENUMERATOR( SNAP_ID_KIND, EQUAL_GAP_Y ),
                                  ENUMERATOR( SNAP_ID_KIND, COPY_GAP_X ),
                                  ENUMERATOR( SNAP_ID_KIND, COPY_GAP_Y ),
                                  ENUMERATOR( SNAP_ID_KIND, GRID_X ),
                                  ENUMERATOR( SNAP_ID_KIND, GRID_Y ) };
    enums["SNAP_GUIDE_STYLE"] = JSON{ ENUMERATOR( SNAP_GUIDE_STYLE, SNAP_LINE ),
                                      ENUMERATOR( SNAP_GUIDE_STYLE, DIMENSION_BRACKET ) };
    enums["SNAP_REFERENCE_KIND"] = JSON{ ENUMERATOR( SNAP_REFERENCE_KIND, NONE ),
                                         ENUMERATOR( SNAP_REFERENCE_KIND, BOUNDS_FEATURE ),
                                         ENUMERATOR( SNAP_REFERENCE_KIND, ANCHOR_POINT ) };

    return JSON{ { "screen_radius", bits( SNAP_SCREEN_RADIUS ) },
                 { "default_ranking_hysteresis", bits( SNAP_DEFAULT_RANKING_HYSTERESIS ) },
                 { "enums", std::move( enums ) } };
}

#undef ENUMERATOR


// LINE, the first INTERSECTABLE_GEOM alternative, has no default constructor, so neither has
// SNAP_OBJECT_PATH; an initialization must name at least its id and geometry.
static_assert( !std::is_default_constructible_v<INTERSECTABLE_GEOM>
               && !std::is_default_constructible_v<SNAP_OBJECT_PATH> );


// T value{} (value initialization; aggregate initialization from an empty list for the
// aggregates) or T value; (default initialization), encoded in place.
template <typename T, typename F>
JSON initialized( bool aValueInit, F aEncode )
{
    if( aValueInit )
    {
        const T value{};
        return aEncode( value );
    }

    T value;
    return aEncode( value );
}


JSON defaultValue( const std::string& aType, bool aValueInit )
{
    if( aType == "SNAP_STABLE_ID" )
        return initialized<SNAP_STABLE_ID>( aValueInit, id );
    if( aType == "SNAP_GUIDE" )
        return initialized<SNAP_GUIDE>( aValueInit, guide );
    if( aType == "SNAP_REFERENCE_PREFERENCE" )
        return initialized<SNAP_REFERENCE_PREFERENCE>( aValueInit, preference );
    if( aType == "SNAP_SOURCE_CONTEXT" )
        return initialized<SNAP_SOURCE_CONTEXT>( aValueInit, context );
    if( aType == "SNAP_CANDIDATE" )
        return initialized<SNAP_CANDIDATE>( aValueInit, candidate );
    if( aType == "SNAP_RESULT" )
        return initialized<SNAP_RESULT>( aValueInit, result );
    if( aType == "SNAP_OBJECT_BOUNDS" )
        return initialized<SNAP_OBJECT_BOUNDS>( aValueInit, bounds );
    if( aType == "SNAP_ALIGNMENT_POINT" )
        return initialized<SNAP_ALIGNMENT_POINT>( aValueInit, alignment );
    if( aType == "SNAP_RESOLVER" )
        return initialized<SNAP_RESOLVER>( aValueInit, resolver );
    if( aType == "SNAP_INFERENCE_PROVIDER" )
        return initialized<SNAP_INFERENCE_PROVIDER>( aValueInit, provider );

    if( aType == "SNAP_OBJECT_PATH" )
        fail( "no default constructor" );

    fail( "unknown type" );
}


// The fewest and most leading members an aggregate initialization of each struct names.
std::pair<size_t, size_t> aggregateArity( const std::string& aType )
{
    if( aType == "SNAP_STABLE_ID" )
        return { 0, 4 };
    if( aType == "SNAP_GUIDE" || aType == "SNAP_REFERENCE_PREFERENCE"
        || aType == "SNAP_OBJECT_BOUNDS" || aType == "SNAP_ALIGNMENT_POINT" )
        return { 0, 3 };
    if( aType == "SNAP_OBJECT_PATH" )
        return { 2, 4 };

    fail( "unknown type" );
}


JSON aggregate( const std::string& aType, const JSON& aFields )
{
    const auto [fewest, most] = aggregateArity( aType );
    const size_t n = aFields.size();

    if( n > most )
        fail( "too many fields" );
    if( n < fewest )
        fail( "too few fields" );

    if( aType == "SNAP_STABLE_ID" )
    {
        const auto kind = n > 0 ? static_cast<SNAP_ID_KIND>( readInt( aFields[0] ) ) : SNAP_ID_KIND{};
        const SNAP_TARGET_ID t = n > 1 ? readTarget( aFields[1] ) : SNAP_TARGET_ID{};
        const int feature = n > 2 ? readInt( aFields[2] ) : 0;
        const int branch = n > 3 ? readInt( aFields[3] ) : 0;

        switch( n )
        {
        case 0: return id( SNAP_STABLE_ID{} );
        case 1: return id( SNAP_STABLE_ID{ kind } );
        case 2: return id( SNAP_STABLE_ID{ kind, t } );
        case 3: return id( SNAP_STABLE_ID{ kind, t, feature } );
        default: return id( SNAP_STABLE_ID{ kind, t, feature, branch } );
        }
    }

    if( aType == "SNAP_GUIDE" )
    {
        const VECTOR2I start = n > 0 ? readPoint( aFields[0] ) : VECTOR2I();
        const VECTOR2I end = n > 1 ? readPoint( aFields[1] ) : VECTOR2I();
        const auto style = n > 2 ? static_cast<SNAP_GUIDE_STYLE>( readInt( aFields[2] ) )
                                 : SNAP_GUIDE_STYLE{};

        switch( n )
        {
        case 0: return guide( SNAP_GUIDE{} );
        case 1: return guide( SNAP_GUIDE{ start } );
        case 2: return guide( SNAP_GUIDE{ start, end } );
        default: return guide( SNAP_GUIDE{ start, end, style } );
        }
    }

    if( aType == "SNAP_REFERENCE_PREFERENCE" )
    {
        const auto kind = n > 0 ? static_cast<SNAP_REFERENCE_KIND>( readInt( aFields[0] ) )
                                : SNAP_REFERENCE_KIND{};
        const int horizontal = n > 1 ? readInt( aFields[1] ) : 0;
        const int vertical = n > 2 ? readInt( aFields[2] ) : 0;

        switch( n )
        {
        case 0: return preference( SNAP_REFERENCE_PREFERENCE{} );
        case 1: return preference( SNAP_REFERENCE_PREFERENCE{ kind } );
        case 2: return preference( SNAP_REFERENCE_PREFERENCE{ kind, horizontal } );
        default: return preference( SNAP_REFERENCE_PREFERENCE{ kind, horizontal, vertical } );
        }
    }

    if( aType == "SNAP_OBJECT_BOUNDS" )
    {
        const SNAP_STABLE_ID stableId = n > 0 ? readId( aFields[0] ) : SNAP_STABLE_ID{};
        const BOX2I          boundsBox = n > 1 ? readBox( aFields[1] ) : BOX2I();
        const auto           parent = n > 2 ? readOptTarget( aFields[2] ) : std::nullopt;

        switch( n )
        {
        case 0: return bounds( SNAP_OBJECT_BOUNDS{} );
        case 1: return bounds( SNAP_OBJECT_BOUNDS{ stableId } );
        case 2: return bounds( SNAP_OBJECT_BOUNDS{ stableId, boundsBox } );
        default: return bounds( SNAP_OBJECT_BOUNDS{ stableId, boundsBox, parent } );
        }
    }

    if( aType == "SNAP_ALIGNMENT_POINT" )
    {
        const SNAP_STABLE_ID stableId = n > 0 ? readId( aFields[0] ) : SNAP_STABLE_ID{};
        const VECTOR2I       position = n > 1 ? readPoint( aFields[1] ) : VECTOR2I();
        const auto           parent = n > 2 ? readOptTarget( aFields[2] ) : std::nullopt;

        switch( n )
        {
        case 0: return alignment( SNAP_ALIGNMENT_POINT{} );
        case 1: return alignment( SNAP_ALIGNMENT_POINT{ stableId } );
        case 2: return alignment( SNAP_ALIGNMENT_POINT{ stableId, position } );
        default: return alignment( SNAP_ALIGNMENT_POINT{ stableId, position, parent } );
        }
    }

    // SNAP_OBJECT_PATH, with two to four leading members.
    const SNAP_STABLE_ID     stableId = readId( aFields[0] );
    const INTERSECTABLE_GEOM geom = readGeometry( aFields[1] );
    const bool               intrinsic = n > 2 ? readBool( aFields[2] ) : false;
    const bool               active = n > 3 ? readBool( aFields[3] ) : false;

    switch( n )
    {
    case 2: return path( SNAP_OBJECT_PATH{ stableId, geom } );
    case 3: return path( SNAP_OBJECT_PATH{ stableId, geom, intrinsic } );
    default: return path( SNAP_OBJECT_PATH{ stableId, geom, intrinsic, active } );
    }
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "constants" )
    {
        checkKeys( aInput, { "op" } );
        return constants();
    }

    if( op == "stable_id_compare" )
    {
        checkKeys( aInput, { "op", "a", "b" } );
        const SNAP_STABLE_ID a = readId( aInput.at( "a" ) );
        const SNAP_STABLE_ID b = readId( aInput.at( "b" ) );
        return JSON{ { "eq", a == b }, { "ne", a != b } };
    }

    if( op == "default" )
    {
        checkKeys( aInput, { "op", "type", "init" } );
        const std::string type = readText( aInput, "type" );
        const std::string init = readText( aInput, "init" );

        if( init != "value" && init != "default" )
            fail( "unknown initialization" );

        return JSON{ { "value", defaultValue( type, init == "value" ) } };
    }

    if( op == "aggregate" )
    {
        checkKeys( aInput, { "op", "type", "fields" } );
        const std::string type = readText( aInput, "type" );
        const JSON&       fields = aInput.at( "fields" );

        if( !fields.is_array() )
            fail( "expected fields" );

        return JSON{ { "value", aggregate( type, fields ) } };
    }

    if( op == "resolver_clock" )
    {
        checkKeys( aInput, { "op" } );
        SNAP_RESOLVER                  resolver;
        SNAP_RESOLVER::CLOCK_CALLBACK& clock = resolver.*Get( CLOCK_TAG() );
        const auto                     before = std::chrono::steady_clock::now();
        const auto                     reading = clock();
        const auto                     after = std::chrono::steady_clock::now();
        return JSON{ { "steady", before <= reading && reading <= after } };
    }

    fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterSnapHeaders( REGISTRY& aRegistry )
{
    aRegistry.Add( SNAP_HEADERS_UNIT, "snap/snap_resolver.h, snap/snap_inference.h", run );
}
} // namespace oracle

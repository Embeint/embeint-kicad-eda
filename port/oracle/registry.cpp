// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include "shims/text_parser.h"
#include "shims/camera_source.h"
#include "shims/camera_header.h"
#include "shims/gerber_values.h"
#include "shims/render_values.h"

namespace oracle
{
void RegisterTextEvalFoundation( REGISTRY& );
void RegisterRayBox3d( REGISTRY& );
void RegisterCadstarParts( REGISTRY& );
void RegisterIdfCommon( REGISTRY& );
void RegisterGeometryUtilsSource( REGISTRY& aRegistry );
void RegisterVertexSetSource( REGISTRY& aRegistry );
void RegisterOvalSource( REGISTRY& aRegistry );
void RegisterTeardropParameters( REGISTRY& aRegistry );
void RegisterRouterSizes( REGISTRY& aRegistry );
void RegisterConvexHullSource( REGISTRY& aRegistry );
void RegisterDirection45Source( REGISTRY& aRegistry );
void RegisterVectorUtilsSource( REGISTRY& aRegistry );
void RegisterBezierGeomManagerSource( REGISTRY& aRegistry );
void RegisterEasyedaPro( REGISTRY& aRegistry );
void RegisterU3d( REGISTRY& );
void RegisterRouterPrimitives( REGISTRY& );
void RegisterMaterialsPalettes( REGISTRY& );
void RegisterNumericEvaluator( REGISTRY& );
void RegisterStringUtilities( REGISTRY& );
void RegisterFontDividers( REGISTRY& aRegistry );
void RegisterReportSeverity( REGISTRY& aRegistry );
void RegisterTrackWidth( REGISTRY& aRegistry );
void RegisterToolbarRegistry( REGISTRY& aRegistry );
void RegisterBomSettings( REGISTRY& aRegistry );
void RegisterBoardEdges( REGISTRY& aRegistry );
void RegisterCommonIoBucket( REGISTRY& aRegistry );
void RegisterPdfUnicode( REGISTRY& aRegistry );
void RegisterPads( REGISTRY& aRegistry );
void RegisterFabModel( REGISTRY& aRegistry );
void RegisterIdentity( REGISTRY& aRegistry );
void RegisterPreviewItemsPureP001( REGISTRY& aRegistry );
void RegisterGeometryPureP002( REGISTRY& aRegistry );
void RegisterUtilBox( REGISTRY& aRegistry );
void RegisterGeometryHeaders( REGISTRY& aRegistry );
void RegisterExample( REGISTRY& aRegistry );
void RegisterMd5( REGISTRY& aRegistry );
void RegisterIec60664( REGISTRY& aRegistry );
void RegisterResistors( REGISTRY& aRegistry );
void RegisterKimathMath( REGISTRY& aRegistry );
void RegisterKimathHeaderHash( REGISTRY& aRegistry );
void RegisterRtreeNode( REGISTRY& aRegistry );
void RegisterMathUtil( REGISTRY& aRegistry );
void RegisterVector( REGISTRY& aRegistry );
void RegisterDynamicRtree( REGISTRY& aRegistry );
void RegisterCowPackedRtree( REGISTRY& aRegistry );
void RegisterEdaAngleSource( REGISTRY& aRegistry );
void RegisterArcChordParams( REGISTRY& aRegistry );
void RegisterDistribute( REGISTRY& aRegistry );
void RegisterArcConstruction( REGISTRY& aRegistry );
void RegisterEllipse( REGISTRY& aRegistry );
void RegisterCircle( REGISTRY& aRegistry );
void RegisterClipper2CoreEngine( REGISTRY& aRegistry );
void RegisterClipper2EngineP001( REGISTRY& aRegistry );
void RegisterClipper2EngineP002( REGISTRY& aRegistry );
void RegisterCoreP001( REGISTRY& aRegistry );
void RegisterCoreIncludeP001( REGISTRY& aRegistry );
void RegisterSeg( REGISTRY& aRegistry );
void RegisterClipper2RectClip( REGISTRY& aRegistry );
void RegisterCoreMapHelpers( REGISTRY& aRegistry );
void RegisterTransformSource( REGISTRY& aRegistry );
void RegisterVector2Wx( REGISTRY& aRegistry );
void RegisterPoissonDisk( REGISTRY& aRegistry );
void RegisterKiplatformPolicy( REGISTRY& aRegistry );
void RegisterKiplatformUnixP001( REGISTRY& aRegistry );
void RegisterKiplatformIncludeP001( REGISTRY& aRegistry );
void RegisterCoreWxStlCompat( REGISTRY& aRegistry );
void RegisterCoreAppIncludeP001( REGISTRY& aRegistry );
void RegisterSexprInclude( REGISTRY& aRegistry );
void RegisterShapeHeadersP003( REGISTRY& aRegistry );
void RegisterClipper2IncludeP002( REGISTRY& aRegistry );
void RegisterSexprParser( REGISTRY& registry );
void RegisterSexprSource( REGISTRY& aRegistry );
void RegisterTrigoSource( REGISTRY& aRegistry );
void RegisterIncludeFontP001( REGISTRY& aRegistry );
void RegisterTrigoHeader( REGISTRY& aRegistry );
void RegisterGeometryHeadersP001( REGISTRY& aRegistry );
void RegisterLineSource( REGISTRY& aRegistry );
void RegisterShapeLineChainHeaders( REGISTRY& aRegistry );
void RegisterTransformTrs( REGISTRY& aRegistry );
void RegisterGridGeometry( REGISTRY& aRegistry );
void RegisterHalfLineSource( REGISTRY& aRegistry );
void RegisterShapeArcSource( REGISTRY& aRegistry );
void RegisterBezierCurves( REGISTRY& aRegistry );
void RegisterKiplatformUnixUiP001( REGISTRY& aRegistry );
#ifdef ORACLE_KIPLATFORM_WXGTK_P001
// Built only with the system libwayland-client headers (see CMakeLists.txt).
void RegisterKiplatformWxgtkP001( REGISTRY& aRegistry );
#endif
void RegisterSnapHeaders( REGISTRY& aRegistry );
void RegisterKiplatformPrintingP001( REGISTRY& aRegistry );
void RegisterKiplatformPolicyHeaderP001( REGISTRY& aRegistry );
void RegisterColor4D( REGISTRY& aRegistry );
void RegisterIncludeIoP001( REGISTRY& aRegistry );
void RegisterViewHeadersP001( REGISTRY& aRegistry );
void RegisterCommonPureP001( REGISTRY& aRegistry );
void RegisterViewP001( REGISTRY& aRegistry );
#ifdef ORACLE_KINNG
// Built only with the system nng headers (see CMakeLists.txt).
void RegisterKinngInclude( REGISTRY& aRegistry );
void RegisterKinngSource( REGISTRY& aRegistry );
#endif
void RegisterShapePolySetHeaders( REGISTRY& aRegistry );
void RegisterKiplatformOsCommonUiP001( REGISTRY& aRegistry );
void RegisterPropertiesP002( REGISTRY& aRegistry );
#ifdef ORACLE_KIPLATFORM_WXGTK_UI_P001
// Built only with the system libwayland-client headers, with the wxgtk Wayland adapter.
void RegisterKiplatformWxgtkUiP001( REGISTRY& aRegistry );
#endif
void RegisterLibraryTableP001( REGISTRY& aRegistry );
void RegisterGalPureP001( REGISTRY& aRegistry );
void RegisterCoreUiHeadersP001( REGISTRY& aRegistry );
void RegisterIncludeUiP010( REGISTRY& aRegistry );
void RegisterIncludePlottersP001( REGISTRY& aRegistry );
void RegisterCommonGalP001( REGISTRY& aRegistry );
void RegisterShapeLineChainSourceP002( REGISTRY& aRegistry );
void RegisterPreviewItemsP001( REGISTRY& aRegistry );
void RegisterPropertiesP001( REGISTRY& aRegistry );
void RegisterCoreUtf8P001( REGISTRY& aRegistry );
void RegisterIncludeThinP004( REGISTRY& aRegistry );
void RegisterIncludeApiP001( REGISTRY& aRegistry );
void RegisterIncludePureP003( REGISTRY& aRegistry );
void RegisterLibraryManagerP001( REGISTRY& aRegistry );
void RegisterIncludePureP001( REGISTRY& aRegistry );
void RegisterIncludeSettingsP001( REGISTRY& aRegistry );
void RegisterIncludePureP005( REGISTRY& aRegistry );
void RegisterShapeFileIo( REGISTRY& aRegistry );
void RegisterIoIdfP001( REGISTRY& aRegistry );
void RegisterShapeLineChainSourceP001( REGISTRY& aRegistry );
void RegisterToolFrameworkP005( REGISTRY& aRegistry );
void RegisterPropertiesSourceP002( REGISTRY& aRegistry );
void RegisterCommonIoP001( REGISTRY& aRegistry );
void RegisterShapeBasicHeaders( REGISTRY& aRegistry );


void REGISTRY::Add( const std::string& aUnit, const std::string& aUpstream, SHIM aShim )
{
    if( aUnit.empty() || aUpstream.empty() || !aShim
        || !m_units.emplace( aUnit, UNIT{ aUpstream, aShim } ).second )
    {
        throw std::logic_error( "invalid or duplicate oracle registration: " + aUnit );
    }
}


#ifdef ORACLE_SUBSET_REGISTRY
// A subset executable (the properties bootstrap and the registry-baseline probe, see
// properties_baseline/) defines RegisterSubset with the adapters it links, and nothing else.
void RegisterSubset( REGISTRY& aRegistry );


REGISTRY MakeRegistry()
{
    REGISTRY registry;
    RegisterSubset( registry );
    return registry;
}
#else
REGISTRY MakeRegistry()
{
    REGISTRY registry;
    RegisterUtilBox( registry );
    RegisterTextParser( registry );
    RegisterCameraSource( registry );
    RegisterCameraHeader( registry );
    RegisterGerberValues( registry );
    RegisterRenderValues( registry );
    RegisterGeometryHeaders( registry );
    RegisterExample( registry );
    RegisterMd5( registry );
    RegisterIec60664( registry );
    RegisterResistors( registry );
    RegisterKimathMath( registry );
    RegisterKimathHeaderHash( registry );
    RegisterRtreeNode( registry );
    RegisterMathUtil( registry );
    RegisterVector( registry );
    RegisterDynamicRtree( registry );
    RegisterCowPackedRtree( registry );
    RegisterEdaAngleSource( registry );
    RegisterArcChordParams( registry );
    RegisterDistribute( registry );
    RegisterArcConstruction( registry );
    RegisterEllipse( registry );
    RegisterCircle( registry );
    RegisterClipper2CoreEngine( registry );
    RegisterClipper2EngineP001( registry );
    RegisterClipper2EngineP002( registry );
    RegisterCoreP001( registry );
    RegisterCoreIncludeP001( registry );
    RegisterSeg( registry );
    RegisterClipper2RectClip( registry );
    RegisterCoreMapHelpers( registry );
    RegisterTransformSource( registry );
    RegisterVector2Wx( registry );
    RegisterPoissonDisk( registry );
    RegisterKiplatformPolicy( registry );
    RegisterKiplatformUnixP001( registry );
    RegisterCoreWxStlCompat( registry );
    RegisterCoreAppIncludeP001( registry );
    RegisterSexprInclude( registry );
    RegisterShapeHeadersP003( registry );
    RegisterClipper2IncludeP002( registry );
    RegisterSexprSource( registry );
    RegisterSexprParser( registry );
    RegisterTrigoSource( registry );
    RegisterKiplatformIncludeP001( registry );
    RegisterIncludeFontP001( registry );
    RegisterTrigoHeader( registry );
    RegisterGeometryHeadersP001( registry );
    RegisterLineSource( registry );
    RegisterShapeLineChainHeaders( registry );
    RegisterTransformTrs( registry );
    RegisterGridGeometry( registry );
    RegisterHalfLineSource( registry );
    RegisterShapeArcSource( registry );
    RegisterBezierCurves( registry );
    RegisterKiplatformUnixUiP001( registry );
#ifdef ORACLE_KIPLATFORM_WXGTK_P001
    RegisterKiplatformWxgtkP001( registry );
#endif
    RegisterSnapHeaders( registry );
    RegisterKiplatformPrintingP001( registry );
    RegisterKiplatformPolicyHeaderP001( registry );
    RegisterColor4D( registry );
    RegisterIncludeIoP001( registry );
    RegisterViewHeadersP001( registry );
    RegisterCommonPureP001( registry );
#ifdef ORACLE_KINNG
    RegisterKinngInclude( registry );
    RegisterKinngSource( registry );
#endif
    RegisterShapePolySetHeaders( registry );
    RegisterKiplatformOsCommonUiP001( registry );
    RegisterViewP001( registry );
    RegisterPropertiesP002( registry );
#ifdef ORACLE_KIPLATFORM_WXGTK_UI_P001
    RegisterKiplatformWxgtkUiP001( registry );
#endif
    RegisterLibraryTableP001( registry );
    RegisterGalPureP001( registry );
    RegisterCoreUiHeadersP001( registry );
    RegisterIncludeUiP010( registry );
    RegisterIncludePlottersP001( registry );
    RegisterCommonGalP001( registry );
    RegisterShapeLineChainSourceP002( registry );
    RegisterPreviewItemsP001( registry );
    RegisterPropertiesP001( registry );
    RegisterCoreUtf8P001( registry );
    RegisterIncludeThinP004( registry );
    RegisterIncludeApiP001( registry );
    RegisterIncludePureP003( registry );
    RegisterLibraryManagerP001( registry );
    RegisterIncludePureP001( registry );
    RegisterIncludeSettingsP001( registry );
    RegisterIncludePureP005( registry );
    RegisterShapeFileIo( registry );
    RegisterIoIdfP001( registry );
    RegisterShapeLineChainSourceP001( registry );
    RegisterToolFrameworkP005( registry );
    RegisterPropertiesSourceP002( registry );
    RegisterCommonIoP001( registry );
    RegisterShapeBasicHeaders( registry );
    RegisterReportSeverity( registry );
    RegisterFontDividers( registry );
    RegisterEasyedaPro( registry );
    RegisterU3d( registry );
    RegisterRouterPrimitives( registry );
    RegisterMaterialsPalettes( registry );
    RegisterNumericEvaluator( registry );
    RegisterStringUtilities( registry );
    RegisterPdfUnicode( registry );
    RegisterPads( registry );
    RegisterFabModel( registry );
    RegisterIdentity( registry );
    RegisterTrackWidth( registry );
    RegisterToolbarRegistry( registry );
    RegisterBomSettings( registry );
    RegisterBoardEdges( registry );
    RegisterCommonIoBucket( registry );
    RegisterPreviewItemsPureP001( registry );
    RegisterVertexSetSource( registry );
    RegisterConvexHullSource( registry );
    RegisterGeometryUtilsSource( registry );
    RegisterVectorUtilsSource( registry );
    RegisterBezierGeomManagerSource( registry );
    RegisterGeometryPureP002( registry );
    RegisterDirection45Source( registry );
    RegisterOvalSource( registry );
    RegisterTeardropParameters( registry );
    RegisterRouterSizes( registry );
    RegisterIdfCommon( registry );
    RegisterCadstarParts( registry );
    RegisterTextEvalFoundation( registry );
    RegisterRayBox3d( registry );
    return registry;
}
#endif


int Integer( const JSON& aInput, const std::string& aName, int aMin, int aMax )
{
    const JSON& value = aInput.at( aName );

    if( !value.is_number_integer() )
        throw std::invalid_argument( "integer out of range: " + aName );

    if( value.is_number_unsigned() )
    {
        const uint64_t number = value.get<uint64_t>();

        if( aMax < 0 || number > static_cast<uint64_t>( aMax )
            || ( aMin > 0 && number < static_cast<uint64_t>( aMin ) ) )
        {
            throw std::invalid_argument( "integer out of range: " + aName );
        }

        return static_cast<int>( number );
    }

    const int64_t number = value.get<int64_t>();

    if( number < aMin || number > aMax )
        throw std::invalid_argument( "integer out of range: " + aName );

    return static_cast<int>( number );
}
} // namespace oracle

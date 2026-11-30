// SPDX-License-Identifier: GPL-3.0-or-later
// Unarmed forwarding of the --wrap fakes of unit libs.kiplatform.os.unix.application.ui.p001.
//
// The fakes in shims/kiplatform_unix_ui_p001.cpp are linked into the shared oracle with every
// KIPLATFORM_UNIX_UI_WRAPPED symbol wrapped, so any other adapter or archive that calls one of
// those functions reaches the fake. Outside a case the fake must behave as the real function:
// this program links the adapter with the same wraps and calls every wrapped function while no
// case is armed. Each call is checked against a direct __real_ call or an observable effect of
// the real function (a property it set, a file it read, a register argument it received). A
// call with an invalid object gets the library's own precondition result and its GLib critical
// (counted here, not printed). Nothing is armed, written outside a private temporary directory
// or sent to a session service.
#include "registry.h"

#include <wx/filefn.h>
#include <wx/filename.h>
#include <wx/string.h>
#include <wx/utils.h>
#include <wx/window.h>

#include <cairo.h>
#include <dirent.h>
#include <fcntl.h>
#include <fnmatch.h>
#include <gio/gio.h>
#include <glib.h>
#include <gtk/gtk.h>
#include <libsecret/secret.h>
#include <poppler.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/file.h>
#include <sys/syscall.h>
#include <unistd.h>

#include <cerrno>
#include <climits>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

// The adapter registers its unit; this program has no registry.
void oracle::REGISTRY::Add( const std::string&, const std::string&, SHIM )
{
}

extern "C"
{
bool __real__Z8wxGetEnvRK8wxStringPS_( const wxString& aVar, wxString* aValue );
wxWindow* __real__Z17wxGetActiveWindowv();
wxWindow* __real__Z19wxGetTopLevelParentP12wxWindowBase( wxWindowBase* aWindow );
const gchar* __real_g_get_user_data_dir();
const gchar* __real_g_get_user_config_dir();
const gchar* __real_g_get_user_cache_dir();
const gchar* __real_g_get_home_dir();
gchar* __real_g_filename_to_uri( const gchar* aFileName, const gchar* aHostName, GError** aError );
gboolean __real_g_file_trash( GFile* aFile, GCancellable* aCancellable, GError** aError );
GMount* __real_g_file_find_enclosing_mount( GFile* aFile, GCancellable* aCancellable,
                                            GError** aError );
GDrive* __real_g_mount_get_drive( GMount* aMount );
gboolean __real_g_drive_is_removable( GDrive* aDrive );
GProxyResolver* __real_g_proxy_resolver_get_default();
gchar** __real_g_proxy_resolver_lookup( GProxyResolver* aResolver, const gchar* aUri,
                                        GCancellable* aCancellable, GError** aError );
long __real_syscall( long aNumber, ... );
char* __real_realpath( const char* aPath, char* aResolved );
char* __realpath_chk( const char* aPath, char* aResolved, size_t aResolvedLen );
pid_t __real_getpid();
char* __real_strerror( int aErrnum );
bool __real__ZN10wxFileName10FileExistsERK8wxString( const wxString& aPath );
int __real_fileno( FILE* aStream );
int __real_fsync( int aFd );
int __real_stat( const char* aPath, struct stat* aBuf );
int __real_lstat( const char* aPath, struct stat* aBuf );
int __real_fstat( int aFd, struct stat* aBuf );
DIR* __real_opendir( const char* aName );
struct dirent64* __real_readdir64( DIR* aDir );
int __real_closedir( DIR* aDir );
ssize_t __real_readlink( const char* aPath, char* aBuf, size_t aSize );
int __real_fnmatch( const char* aPattern, const char* aString, int aFlags );
int __real_access( const char* aPath, int aMode );
gboolean __real_secret_password_store_finish( GAsyncResult* aResult, GError** aError );
gchar* __real_secret_password_lookup_finish( GAsyncResult* aResult, GError** aError );
GHashTable* __real_secret_attributes_build( const SecretSchema* aSchema, ... );
gboolean __real_secret_password_store_sync( const SecretSchema* aSchema, const gchar* aCollection,
                                            const gchar* aLabel, const gchar* aPassword,
                                            GCancellable* aCancellable, GError** aError, ... );
void __real_secret_password_store( const SecretSchema* aSchema, const gchar* aCollection,
                                   const gchar* aLabel, const gchar* aPassword,
                                   GCancellable* aCancellable, GAsyncReadyCallback aCallback,
                                   gpointer aUserData, ... );
gchar* __real_secret_password_lookup_sync( const SecretSchema* aSchema,
                                           GCancellable* aCancellable, GError** aError, ... );
void __real_secret_password_lookup( const SecretSchema* aSchema, GCancellable* aCancellable,
                                    GAsyncReadyCallback aCallback, gpointer aUserData, ... );
gboolean __real_secret_password_clear_sync( const SecretSchema* aSchema,
                                            GCancellable* aCancellable, GError** aError, ... );
GList* __real_secret_service_search_sync( SecretService* aService, const SecretSchema* aSchema,
                                          GHashTable* aAttributes, SecretSearchFlags aFlags,
                                          GCancellable* aCancellable, GError** aError );
gboolean __real_secret_item_get_locked( SecretItem* aItem );
SecretValue* __real_secret_item_get_secret( SecretItem* aItem );
PopplerDocument* __real_poppler_document_new_from_file( const char* aUri, const char* aPassword,
                                                        GError** aError );
void __real_poppler_page_get_size( PopplerPage* aPage, double* aWidth, double* aHeight );
GtkPrintOperationResult __real_gtk_print_operation_run( GtkPrintOperation*      aOp,
                                                        GtkPrintOperationAction aAction,
                                                        GtkWindow* aParent, GError** aError );
cairo_t* __real_gtk_print_context_get_cairo_context( GtkPrintContext* aContext );
double __real_gtk_print_context_get_width( GtkPrintContext* aContext );
double __real_gtk_print_context_get_height( GtkPrintContext* aContext );
GtkWidget* __real_gtk_widget_get_toplevel( GtkWidget* aWidget );
gboolean __real_gtk_widget_is_toplevel( GtkWidget* aWidget );
}


namespace
{
int         s_failures = 0;
int         s_checks = 0;
int         s_criticals = 0;
int         s_messages = 0;
std::string s_dir;


void check( bool aOk, const char* aWhat )
{
    ++s_checks;

    if( !aOk )
    {
        ++s_failures;
        std::fprintf( stderr, "FAIL: %s\n", aWhat );
    }
}


bool same( const char* aA, const char* aB )
{
    return ( !aA && !aB ) || ( aA && aB && std::strcmp( aA, aB ) == 0 );
}


// The GLib log writer this program installs through the wrapped g_log_set_writer_func: it
// counts criticals (the precondition failures below) and passes every other message on.
GLogWriterOutput countingWriter( GLogLevelFlags aLevel, const GLogField* aFields, gsize aCount,
                                 gpointer aUserData )
{
    if( aLevel & G_LOG_LEVEL_CRITICAL )
    {
        ++s_criticals;
        return G_LOG_WRITER_HANDLED;
    }

    ++s_messages;
    return g_log_writer_default( aLevel, aFields, aCount, aUserData );
}


// The criticals a call logs.
template <typename F>
int criticals( F&& aCall )
{
    const int before = s_criticals;
    aCall();
    return s_criticals - before;
}


std::string path( const char* aName )
{
    return s_dir + "/" + aName;
}


void writeFile( const std::string& aPath, const std::string& aBytes )
{
    FILE* fp = fopen( aPath.c_str(), "wb" );
    check( fp && std::fwrite( aBytes.data(), 1, aBytes.size(), fp ) == aBytes.size(),
           "write fixture" );

    if( fp )
        fclose( fp );
}


// A one-page 200 x 100 pt PDF with an exact cross-reference table.
std::string minimalPdf()
{
    const char* objects[] = { "<< /Type /Catalog /Pages 2 0 R >>",
                              "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
                              "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] >>" };
    std::string pdf = "%PDF-1.4\n";
    std::vector<size_t> offsets;

    for( size_t i = 0; i < 3; ++i )
    {
        offsets.push_back( pdf.size() );
        pdf += std::to_string( i + 1 ) + " 0 obj\n" + objects[i] + "\nendobj\n";
    }

    const size_t xref = pdf.size();
    pdf += "xref\n0 4\n0000000000 65535 f \n";

    for( size_t offset : offsets )
    {
        char entry[32];
        std::snprintf( entry, sizeof entry, "%010zu 00000 n \n", offset );
        pdf += entry;
    }

    pdf += "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n" + std::to_string( xref ) + "\n%%EOF\n";
    return pdf;
}


void wxProcessServices()
{
    check( wxSetEnv( wxS( "KIPLATFORM_UNIX_UI_UNARMED" ), wxS( "forwarded" ) ),
           "wxSetEnv forwards" );
    wxString real;
    wxString wrapped;
    check( __real__Z8wxGetEnvRK8wxStringPS_( wxS( "KIPLATFORM_UNIX_UI_UNARMED" ), &real )
                   && real == wxS( "forwarded" ),
           "wxSetEnv set the process environment" );
    check( wxGetEnv( wxS( "KIPLATFORM_UNIX_UI_UNARMED" ), &wrapped ) && wrapped == real,
           "wxGetEnv forwards" );
    check( wxGetActiveWindow() == __real__Z17wxGetActiveWindowv(), "wxGetActiveWindow forwards" );
    check( wxGetTopLevelParent( nullptr ) == __real__Z19wxGetTopLevelParentP12wxWindowBase( nullptr ),
           "wxGetTopLevelParent forwards" );
}


void glibObjects()
{
    GError* error = g_error_new_literal( g_quark_from_static_string( "unarmed" ), 1, "x" );
    g_error_free( error );
    GError* cleared = g_error_new_literal( g_quark_from_static_string( "unarmed" ), 2, "y" );
    g_clear_error( &cleared );
    check( cleared == nullptr, "g_clear_error forwards" );

    GObject* object = static_cast<GObject*>( g_object_new( G_TYPE_OBJECT, nullptr ) );
    check( reinterpret_cast<GTypeInstance*>( object )
                   == g_type_check_instance_cast( reinterpret_cast<GTypeInstance*>( object ),
                                                  G_TYPE_OBJECT ),
           "g_type_check_instance_cast forwards" );
    bool finalized = false;
    g_object_weak_ref(
            object, []( gpointer aFlag, GObject* ) { *static_cast<bool*>( aFlag ) = true; },
            &finalized );
    const gulong handler = g_signal_connect_data( object, "notify", G_CALLBACK( +[]() {} ),
                                                  nullptr, nullptr, static_cast<GConnectFlags>( 0 ) );
    check( handler > 0 && g_signal_handler_is_connected( object, handler ),
           "g_signal_connect_data forwards" );
    g_object_unref( object );
    check( finalized, "g_object_unref forwards" );

    g_free( g_strdup( "x" ) );
    g_strfreev( g_strsplit( "a,b", ",", -1 ) );
    int freed = 0;
    GList* list = g_list_append( nullptr, &freed );
    list = g_list_append( list, &freed );
    g_list_free_full( list, []( gpointer aCount ) { ++*static_cast<int*>( aCount ); } );
    check( freed == 2, "g_list_free_full forwards" );
    int destroyed = 0;
    GHashTable* table = g_hash_table_new_full( g_str_hash, g_str_equal, nullptr,
                                               []( gpointer aCount )
                                               { ++*static_cast<int*>( aCount ); } );
    g_hash_table_insert( table, const_cast<char*>( "k" ), &destroyed );
    g_hash_table_unref( table );
    check( destroyed == 1, "g_hash_table_unref forwards" );

    check( same( g_get_user_data_dir(), __real_g_get_user_data_dir() ), "g_get_user_data_dir" );
    check( same( g_get_user_config_dir(), __real_g_get_user_config_dir() ),
           "g_get_user_config_dir" );
    check( same( g_get_user_cache_dir(), __real_g_get_user_cache_dir() ), "g_get_user_cache_dir" );
    check( same( g_get_home_dir(), __real_g_get_home_dir() ), "g_get_home_dir" );
    gchar* uri = g_filename_to_uri( "/tmp/a b", nullptr, nullptr );
    gchar* realUri = __real_g_filename_to_uri( "/tmp/a b", nullptr, nullptr );
    check( same( uri, realUri ) && same( uri, "file:///tmp/a%20b" ), "g_filename_to_uri" );
    g_free( uri );
    g_free( realUri );
}


void gioFiles()
{
    GFile* file = g_file_new_for_path( "/tmp/kiplatform/x.txt" );
    gchar* filePath = g_file_get_path( file );
    gchar* base = g_file_get_basename( file );
    GFile* parent = g_file_get_parent( file );
    gchar* parentPath = parent ? g_file_get_path( parent ) : nullptr;
    check( same( filePath, "/tmp/kiplatform/x.txt" ), "g_file_new_for_path, g_file_get_path" );
    check( same( base, "x.txt" ), "g_file_get_basename forwards" );
    check( same( parentPath, "/tmp/kiplatform" ), "g_file_get_parent forwards" );
    g_free( filePath );
    g_free( base );
    g_free( parentPath );
    g_object_unref( parent );
    g_object_unref( file );

    GFile* fromUri = g_file_new_for_uri( "file:///tmp/y" );
    gchar* uriPath = g_file_get_path( fromUri );
    check( same( uriPath, "/tmp/y" ), "g_file_new_for_uri forwards" );
    g_free( uriPath );
    g_object_unref( fromUri );

    // A missing file: trashing and finding its mount fail with the real errors and touch nothing.
    GFile*  missing = g_file_new_for_path( path( "missing" ).c_str() );
    GError* error = nullptr;
    GError* realError = nullptr;
    const gboolean trashed = g_file_trash( missing, nullptr, &error );
    const gboolean realTrashed = __real_g_file_trash( missing, nullptr, &realError );
    check( !trashed && trashed == realTrashed && error && realError && error->code == realError->code,
           "g_file_trash forwards" );
    g_clear_error( &error );
    g_clear_error( &realError );
    GMount* mount = g_file_find_enclosing_mount( missing, nullptr, &error );
    GMount* realMount = __real_g_file_find_enclosing_mount( missing, nullptr, &realError );
    check( !mount && !realMount && error && realError && error->code == realError->code,
           "g_file_find_enclosing_mount forwards" );
    g_clear_error( &error );
    g_clear_error( &realError );
    g_object_unref( missing );

    GDrive*  drive = nullptr;
    gboolean removable = TRUE;
    check( criticals( [&]() { drive = g_mount_get_drive( nullptr ); } ) == 1 && !drive
                   && !__real_g_mount_get_drive( nullptr ),
           "g_mount_get_drive forwards" );
    check( criticals( [&]() { removable = g_drive_is_removable( nullptr ); } ) == 1
                   && removable == __real_g_drive_is_removable( nullptr ),
           "g_drive_is_removable forwards" );

    // With no GIO modules the default resolver is GLib's own direct resolver.
    GProxyResolver* resolver = g_proxy_resolver_get_default();
    check( resolver && resolver == __real_g_proxy_resolver_get_default(),
           "g_proxy_resolver_get_default forwards" );
    gchar** proxies = g_proxy_resolver_lookup( resolver, "http://example.invalid/", nullptr,
                                               nullptr );
    gchar** realProxies = __real_g_proxy_resolver_lookup( resolver, "http://example.invalid/",
                                                          nullptr, nullptr );
    check( proxies && realProxies && same( proxies[0], realProxies[0] ),
           "g_proxy_resolver_lookup forwards" );
    g_strfreev( proxies );
    g_strfreev( realProxies );
}


void cLibrary()
{
    // syscall: the number alone, three register arguments, and six with the last on the stack.
    check( syscall( SYS_gettid ) == __real_syscall( SYS_gettid ) && syscall( SYS_gettid ) == gettid(),
           "syscall( SYS_gettid ) forwards with no further argument" );
    check( syscall( SYS_getpid ) == getpid(), "syscall( SYS_getpid ) forwards" );
    const std::string page = path( "pages" );
    std::string bytes( 8192, 'a' );
    bytes.replace( 4096, 4, "page" );
    writeFile( page, bytes );
    const int fd = open( page.c_str(), O_RDONLY );
    check( fd >= 0, "open forwards" );
    char head[4] = {};
    check( syscall( SYS_pread64, fd, head, 4L, 4096L ) == 4 && std::memcmp( head, "page", 4 ) == 0,
           "syscall forwards register arguments" );
    void* mapped = reinterpret_cast<void*>(
            syscall( SYS_mmap, 0L, 4096L, static_cast<long>( PROT_READ ),
                     static_cast<long>( MAP_PRIVATE ), static_cast<long>( fd ), 4096L ) );
    check( mapped != MAP_FAILED && std::memcmp( mapped, "page", 4 ) == 0,
           "syscall forwards the stacked sixth argument" );

    if( mapped != MAP_FAILED )
        check( syscall( SYS_munmap, mapped, 4096L ) == 0, "syscall( SYS_munmap ) forwards" );

    // mmap, mmap64, madvise and munmap of the same file.
    for( bool large : { false, true } )
    {
        void* view = large ? mmap64( nullptr, 4096, PROT_READ, MAP_PRIVATE, fd, 4096 )
                           : mmap( nullptr, 4096, PROT_READ, MAP_PRIVATE, fd, 4096 );
        check( view != MAP_FAILED && std::memcmp( view, "page", 4 ) == 0, "mmap forwards" );

        if( view != MAP_FAILED )
        {
            check( madvise( view, 4096, MADV_SEQUENTIAL ) == 0, "madvise forwards" );
            check( munmap( view, 4096 ) == 0, "munmap forwards" );
        }
    }

    struct stat st = {};
    struct stat realSt = {};
    check( fstat( fd, &st ) == 0 && __real_fstat( fd, &realSt ) == 0 && st.st_size == 8192
                   && st.st_ino == realSt.st_ino,
           "fstat forwards" );
    struct stat64 st64 = {};
    check( fstat64( fd, &st64 ) == 0 && st64.st_size == 8192, "fstat64 forwards" );
    check( close( fd ) == 0 && close( fd ) == -1, "close forwards" );

    check( stat( page.c_str(), &st ) == 0 && __real_stat( page.c_str(), &realSt ) == 0
                   && st.st_ino == realSt.st_ino && st.st_size == 8192,
           "stat forwards" );
    check( stat64( page.c_str(), &st64 ) == 0 && st64.st_ino == realSt.st_ino, "stat64 forwards" );

    // open and open64 pass the mode on only when the flags carry one.
    const mode_t mask = umask( 0 );

    for( bool large : { false, true } )
    {
        const std::string created = path( large ? "created64" : "created" );
        const int         out = large ? open64( created.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0604 )
                                      : open( created.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0640 );
        check( out >= 0 && stat( created.c_str(), &st ) == 0
                       && ( st.st_mode & 0777 ) == ( large ? 0604u : 0640u ),
               "open forwards O_CREAT with its mode" );
        close( out );
        const int dir = large ? open64( s_dir.c_str(), O_RDONLY | O_DIRECTORY )
                              : open( s_dir.c_str(), O_RDONLY | O_DIRECTORY );
        check( dir >= 0, "open forwards O_DIRECTORY without a mode" );
        close( dir );
    }

    umask( mask );
    const std::string target = path( "created" );
    check( chmod( target.c_str(), 0600 ) == 0 && __real_stat( target.c_str(), &realSt ) == 0
                   && ( realSt.st_mode & 0777 ) == 0600,
           "chmod forwards" );

    const std::string link = path( "link" );
    check( symlink( "created", link.c_str() ) == 0, "symlink fixture" );
    check( lstat( link.c_str(), &st ) == 0 && S_ISLNK( st.st_mode )
                   && __real_lstat( link.c_str(), &realSt ) == 0 && st.st_ino == realSt.st_ino,
           "lstat forwards" );
    check( lstat64( link.c_str(), &st64 ) == 0 && S_ISLNK( st64.st_mode ), "lstat64 forwards" );
    char buf[64] = {};
    char realBuf[64] = {};
    const ssize_t length = readlink( link.c_str(), buf, sizeof buf );
    check( length == 7 && length == __real_readlink( link.c_str(), realBuf, sizeof realBuf )
                   && std::memcmp( buf, realBuf, 7 ) == 0,
           "readlink forwards" );

    // Directory listing: the same number of entries through readdir, readdir64 and the real one.
    auto count = [&]( int aWay )
    {
        DIR* dir = aWay == 2 ? __real_opendir( s_dir.c_str() ) : opendir( s_dir.c_str() );
        int  entries = 0;

        if( !dir )
            return -1;

        while( aWay == 0 ? readdir( dir ) != nullptr
                         : ( aWay == 1 ? readdir64( dir ) : __real_readdir64( dir ) ) != nullptr )
        {
            ++entries;
        }

        const int closed = aWay == 2 ? __real_closedir( dir ) : closedir( dir );
        return closed == 0 ? entries : -1;
    };
    const int entries = count( 2 );
    check( entries > 2 && count( 0 ) == entries && count( 1 ) == entries,
           "opendir, readdir, readdir64 and closedir forward" );

    check( fnmatch( "*.KICAD_SCH", "a.kicad_sch", FNM_CASEFOLD ) == 0
                   && fnmatch( "*.x", "a.y", 0 ) == __real_fnmatch( "*.x", "a.y", 0 ),
           "fnmatch forwards" );
    check( access( page.c_str(), R_OK ) == 0 && access( path( "missing" ).c_str(), F_OK ) == -1
                   && __real_access( path( "missing" ).c_str(), F_OK ) == -1,
           "access forwards" );

    char* resolved = realpath( ( s_dir + "/./pages" ).c_str(), nullptr );
    char* realResolved = __real_realpath( ( s_dir + "/./pages" ).c_str(), nullptr );
    check( same( resolved, realResolved ) && same( resolved, page.c_str() ), "realpath forwards" );
    free( resolved );
    free( realResolved );
    free( malloc( 16 ) );

    const int self = getpriority( PRIO_PROCESS, 0 );
    check( setpriority( PRIO_PROCESS, 0, self ) == 0 && getpriority( PRIO_PROCESS, 0 ) == self,
           "setpriority forwards" );

    // Streams: fopen, fopen64, fileno, posix_fadvise(64), fseek, ftell, fread, fflush, fsync,
    // fclose.
    for( bool large : { false, true } )
    {
        FILE* fp = large ? fopen64( page.c_str(), "rb" ) : fopen( page.c_str(), "rb" );
        check( fp != nullptr, "fopen forwards" );

        if( !fp )
            continue;

        const int stream = fileno( fp );
        check( stream >= 0 && stream == __real_fileno( fp ), "fileno forwards" );
        check( ( large ? posix_fadvise64( stream, 0, 0, POSIX_FADV_SEQUENTIAL )
                       : posix_fadvise( stream, 0, 0, POSIX_FADV_SEQUENTIAL ) )
                       == 0,
               "posix_fadvise forwards" );
        check( fseek( fp, 0, SEEK_END ) == 0 && ftell( fp ) == 8192, "fseek and ftell forward" );
        char word[5] = {};
        check( fseek( fp, 4096, SEEK_SET ) == 0 && fread( word, 1, 4, fp ) == 4
                       && std::strcmp( word, "page" ) == 0,
               "fread forwards" );
        check( fflush( fp ) == 0, "fflush forwards" );
        check( fsync( stream ) == __real_fsync( stream ), "fsync forwards" );
        check( fclose( fp ) == 0, "fclose forwards" );
    }
}


const SecretSchema* schema()
{
    static const SecretSchema s = { "org.kicad.unarmed",
                                    SECRET_SCHEMA_NONE,
                                    { { "service", SECRET_SCHEMA_ATTRIBUTE_STRING },
                                      { "user", SECRET_SCHEMA_ATTRIBUTE_STRING },
                                      { nullptr, SECRET_SCHEMA_ATTRIBUTE_STRING } } };
    return &s;
}


// The calls of os/common/io.cpp (libs.kiplatform.os.common.application.ui.p001), wrapped by
// the same layer: each reaches the real function, on files in the private directory.
void commonIo()
{
    check( getpid() == __real_getpid() && getpid() == syscall( SYS_getpid ), "getpid forwards" );
    const std::string message = strerror( ENOENT );
    check( message == __real_strerror( ENOENT ) && !message.empty(), "strerror forwards" );

    const std::string file = path( "common" );
    const int         out = open( file.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0600 );
    FILE*             fp = out >= 0 ? fdopen( out, "wb" ) : nullptr;
    check( fp != nullptr, "fdopen forwards" );

    if( fp )
    {
        check( std::fwrite( "abcd", 1, 4, fp ) == 4 && fclose( fp ) == 0, "fwrite forwards" );
        struct stat st = {};
        check( stat( file.c_str(), &st ) == 0 && st.st_size == 4, "fwrite reached the file" );
    }

    const int fd = open( file.c_str(), O_RDWR );
    char      buf[4] = {};
    check( fd >= 0 && write( fd, "xyz", 3 ) == 3, "write forwards" );
    check( lseek( fd, 0, SEEK_SET ) == 0 && lseek64( fd, 1, SEEK_SET ) == 1, "lseek forwards" );
    check( read( fd, buf, 2 ) == 2 && std::memcmp( buf, "yz", 2 ) == 0, "read forwards" );
    struct stat st = {};
    check( ftruncate( fd, 1 ) == 0 && fstat( fd, &st ) == 0 && st.st_size == 1,
           "ftruncate forwards" );
    check( ftruncate64( fd, 0 ) == 0 && fstat( fd, &st ) == 0 && st.st_size == 0,
           "ftruncate64 forwards" );
    check( flock( fd, LOCK_EX | LOCK_NB ) == 0 && flock( fd, LOCK_UN ) == 0, "flock forwards" );
    close( fd );

    const std::string moved = path( "common-moved" );
    check( rename( file.c_str(), moved.c_str() ) == 0 && stat( moved.c_str(), &st ) == 0
                   && stat( file.c_str(), &st ) == -1,
           "rename forwards" );
    check( wxFileName::FileExists( wxString::FromUTF8( moved ) )
                   && __real__ZN10wxFileName10FileExistsERK8wxString( wxString::FromUTF8( moved ) )
                   && !wxFileName::FileExists( wxString::FromUTF8( file ) ),
           "wxFileName::FileExists forwards" );
    check( wxRemoveFile( wxString::FromUTF8( moved ) ) && stat( moved.c_str(), &st ) == -1,
           "wxRemoveFile forwards" );

    const int again = open( file.c_str(), O_CREAT | O_EXCL | O_WRONLY, 0600 );
    close( again );
    check( again >= 0 && unlink( file.c_str() ) == 0 && unlink( file.c_str() ) == -1
                   && errno == ENOENT,
           "unlink forwards" );

    char resolved[PATH_MAX] = {};
    check( __realpath_chk( ( s_dir + "/./pages" ).c_str(), resolved, sizeof resolved ) == resolved
                   && path( "pages" ) == resolved,
           "__realpath_chk forwards" );
}


void libsecret()
{
    // Attributes are built locally; the password calls fail a precondition (an invalid label
    // or cancellable) inside libsecret, before any secret service is contacted.
    GHashTable* table = secret_attributes_build( schema(), "service", "kicad", "user", "u",
                                                 nullptr );
    GHashTable* realTable = __real_secret_attributes_build( schema(), "service", "kicad", "user",
                                                            "u", nullptr );
    check( table && realTable && g_hash_table_size( table ) == 2
                   && same( static_cast<const char*>( g_hash_table_lookup( table, "service" ) ),
                            "kicad" )
                   && same( static_cast<const char*>( g_hash_table_lookup( table, "user" ) ),
                            static_cast<const char*>( g_hash_table_lookup( realTable, "user" ) ) ),
           "secret_attributes_build forwards its attribute list" );
    g_hash_table_unref( table );
    g_hash_table_unref( realTable );

    GObject* notCancellable = static_cast<GObject*>( g_object_new( G_TYPE_OBJECT, nullptr ) );
    auto*    badCancellable = reinterpret_cast<GCancellable*>( notCancellable );
    gboolean stored = TRUE;
    gboolean realStored = TRUE;
    check( criticals( [&]() { stored = secret_password_store_sync( schema(), nullptr, nullptr, "pw",
                                                                   nullptr, nullptr, "service",
                                                                   "s", nullptr ); } )
                           == 1
                   && criticals( [&]() { realStored = __real_secret_password_store_sync(
                                                 schema(), nullptr, nullptr, "pw", nullptr,
                                                 nullptr, "service", "s", nullptr ); } )
                              == 1
                   && !stored && !realStored,
           "secret_password_store_sync forwards" );
    bool called = false;
    auto done = []( GObject*, GAsyncResult*, gpointer aCalled ) { *static_cast<bool*>( aCalled ) = true; };
    check( criticals( [&]() { secret_password_store( schema(), nullptr, nullptr, "pw", nullptr,
                                                     done, &called, "service", "s", nullptr ); } )
                           == 1
                   && criticals( [&]() { __real_secret_password_store( schema(), nullptr, nullptr,
                                                                       "pw", nullptr, done, &called,
                                                                       "service", "s", nullptr ); } )
                              == 1
                   && !called,
           "secret_password_store forwards" );
    gchar* secret = reinterpret_cast<gchar*>( 1 );
    gchar* realSecret = reinterpret_cast<gchar*>( 1 );
    check( criticals( [&]() { secret = secret_password_lookup_sync( schema(), badCancellable,
                                                                    nullptr, "service", "s",
                                                                    nullptr ); } )
                           == 1
                   && criticals( [&]() { realSecret = __real_secret_password_lookup_sync(
                                                 schema(), badCancellable, nullptr, "service",
                                                 "s", nullptr ); } )
                              == 1
                   && !secret && !realSecret,
           "secret_password_lookup_sync forwards" );
    check( criticals( [&]() { secret_password_lookup( schema(), badCancellable, done, &called,
                                                      "service", "s", nullptr ); } )
                           == 1
                   && criticals( [&]() { __real_secret_password_lookup( schema(), badCancellable,
                                                                        done, &called, "service",
                                                                        "s", nullptr ); } )
                              == 1
                   && !called,
           "secret_password_lookup forwards" );
    gboolean cleared = TRUE;
    gboolean realCleared = TRUE;
    check( criticals( [&]() { cleared = secret_password_clear_sync( schema(), badCancellable,
                                                                    nullptr, "service", "s",
                                                                    nullptr ); } )
                           == 1
                   && criticals( [&]() { realCleared = __real_secret_password_clear_sync(
                                                 schema(), badCancellable, nullptr, "service",
                                                 "s", nullptr ); } )
                              == 1
                   && !cleared && !realCleared,
           "secret_password_clear_sync forwards" );
    g_object_unref( notCancellable );

    gboolean finished = TRUE;
    gchar*   found = reinterpret_cast<gchar*>( 1 );
    check( criticals( [&]() { finished = secret_password_store_finish( nullptr, nullptr ); } ) == 1
                   && finished == __real_secret_password_store_finish( nullptr, nullptr ),
           "secret_password_store_finish forwards" );
    check( criticals( [&]() { found = secret_password_lookup_finish( nullptr, nullptr ); } ) == 1
                   && found == __real_secret_password_lookup_finish( nullptr, nullptr ),
           "secret_password_lookup_finish forwards" );
    // An object that is not a SecretService fails the first precondition, before the
    // attributes are validated or the default service is looked up.
    GObject*    notService = static_cast<GObject*>( g_object_new( G_TYPE_OBJECT, nullptr ) );
    auto*       badService = reinterpret_cast<SecretService*>( notService );
    GHashTable* query = secret_attributes_build( schema(), "service", "kicad", nullptr );
    GList*      items = reinterpret_cast<GList*>( 1 );
    check( criticals( [&]() { items = secret_service_search_sync( badService, schema(), query,
                                                                  SECRET_SEARCH_ALL, nullptr,
                                                                  nullptr ); } )
                           == 1
                   && items == __real_secret_service_search_sync( badService, schema(), query,
                                                                 SECRET_SEARCH_ALL, nullptr,
                                                                 nullptr ),
           "secret_service_search_sync forwards" );
    g_hash_table_unref( query );
    g_object_unref( notService );
    gboolean     locked = TRUE;
    SecretValue* itemSecret = reinterpret_cast<SecretValue*>( 1 );
    check( criticals( [&]() { locked = secret_item_get_locked( nullptr ); } ) == 1
                   && locked == __real_secret_item_get_locked( nullptr ),
           "secret_item_get_locked forwards" );
    check( criticals( [&]() { itemSecret = secret_item_get_secret( nullptr ); } ) == 1
                   && itemSecret == __real_secret_item_get_secret( nullptr ),
           "secret_item_get_secret forwards" );

    SecretValue* value = secret_value_new( "pw", -1, "text/plain" );
    check( same( secret_value_get_text( value ), "pw" ), "secret_value_get_text forwards" );
    secret_value_unref( value );
}


void poppler( cairo_t* aCairo )
{
    const std::string file = path( "page.pdf" );
    writeFile( file, minimalPdf() );
    gchar*           uri = g_filename_to_uri( file.c_str(), nullptr, nullptr );
    PopplerDocument* doc = poppler_document_new_from_file( uri, nullptr, nullptr );
    PopplerDocument* realDoc = __real_poppler_document_new_from_file( uri, nullptr, nullptr );
    g_free( uri );
    check( doc && realDoc, "poppler_document_new_from_file forwards" );

    if( !doc || !realDoc )
        return;

    check( poppler_document_get_n_pages( doc ) == 1, "poppler_document_get_n_pages forwards" );
    PopplerPage* page = poppler_document_get_page( doc, 0 );
    PopplerPage* realPage = poppler_document_get_page( realDoc, 0 );
    check( page && realPage, "poppler_document_get_page forwards" );

    if( page && realPage )
    {
        double width = 0, height = 0, realWidth = 0, realHeight = 0;
        poppler_page_get_size( page, &width, &height );
        __real_poppler_page_get_size( realPage, &realWidth, &realHeight );
        check( width == 200.0 && height == 100.0 && width == realWidth && height == realHeight,
               "poppler_page_get_size forwards" );
        poppler_page_render( page, aCairo );
        check( cairo_status( aCairo ) == CAIRO_STATUS_SUCCESS, "poppler_page_render forwards" );
    }

    if( page )
        g_object_unref( page );

    if( realPage )
        g_object_unref( realPage );

    g_object_unref( doc );
    g_object_unref( realDoc );
}


void gtkPrinting()
{
    // Construction and properties only: running an operation needs a display.
    GtkPrintOperation* op = gtk_print_operation_new();
    check( op != nullptr, "gtk_print_operation_new forwards" );

    if( !op )
        return;

    gboolean fullPage = FALSE;
    GtkUnit  unit = GTK_UNIT_NONE;
    gchar*   job = nullptr;
    gint     pages = 0;
    gint     current = 0;
    gtk_print_operation_set_use_full_page( op, TRUE );
    gtk_print_operation_set_unit( op, GTK_UNIT_POINTS );
    gtk_print_operation_set_job_name( op, "unarmed" );
    gtk_print_operation_set_n_pages( op, 3 );
    gtk_print_operation_set_current_page( op, 1 );
    g_object_get( op, "use-full-page", &fullPage, "unit", &unit, "job-name", &job, "n-pages",
                  &pages, "current-page", &current, nullptr );
    check( fullPage && unit == GTK_UNIT_POINTS && same( job, "unarmed" ) && pages == 3
                   && current == 1,
           "gtk_print_operation setters forward" );
    g_free( job );

    GtkPrintSettings* settings = gtk_print_settings_new();
    gtk_print_settings_set( settings, "kiplatform", "forwarded" );
    GtkPrintSettings* copy = gtk_print_settings_copy( settings );
    check( same( gtk_print_settings_get( copy, "kiplatform" ), "forwarded" ),
           "gtk_print_settings_new, set, copy and get forward" );
    gtk_print_settings_unset( settings, "kiplatform" );
    check( gtk_print_settings_get( settings, "kiplatform" ) == nullptr,
           "gtk_print_settings_unset forwards" );
    gtk_print_settings_set_print_pages( settings, GTK_PRINT_PAGES_CURRENT );
    check( gtk_print_settings_get_print_pages( settings ) == GTK_PRINT_PAGES_CURRENT,
           "gtk_print_settings_set_print_pages forwards" );
    gtk_print_operation_set_print_settings( op, settings );
    check( gtk_print_operation_get_print_settings( op ) == settings,
           "gtk_print_operation_set/get_print_settings forward" );
    gtk_print_operation_cancel( op );
    g_object_unref( copy );
    g_object_unref( settings );
    g_object_unref( op );

    GtkPrintOperationResult result = GTK_PRINT_OPERATION_RESULT_APPLY;
    check( criticals( [&]() { result = gtk_print_operation_run(
                                      nullptr, GTK_PRINT_OPERATION_ACTION_PRINT, nullptr,
                                      nullptr ); } )
                           == 1
                   && result == __real_gtk_print_operation_run(
                                        nullptr, GTK_PRINT_OPERATION_ACTION_PRINT, nullptr,
                                        nullptr ),
           "gtk_print_operation_run forwards" );
    cairo_t* context = reinterpret_cast<cairo_t*>( 1 );
    double   width = 1;
    double   height = 1;
    check( criticals( [&]() { context = gtk_print_context_get_cairo_context( nullptr ); } ) == 1
                   && context == __real_gtk_print_context_get_cairo_context( nullptr ),
           "gtk_print_context_get_cairo_context forwards" );
    check( criticals( [&]() { width = gtk_print_context_get_width( nullptr ); } ) == 1
                   && width == __real_gtk_print_context_get_width( nullptr ),
           "gtk_print_context_get_width forwards" );
    check( criticals( [&]() { height = gtk_print_context_get_height( nullptr ); } ) == 1
                   && height == __real_gtk_print_context_get_height( nullptr ),
           "gtk_print_context_get_height forwards" );

    GtkPageSetup* setup = gtk_page_setup_new();
    gtk_page_setup_set_orientation( setup, GTK_PAGE_ORIENTATION_LANDSCAPE );
    check( gtk_page_setup_get_orientation( setup ) == GTK_PAGE_ORIENTATION_LANDSCAPE,
           "gtk_page_setup_set_orientation forwards" );
    g_object_unref( setup );

    GtkWidget* toplevel = reinterpret_cast<GtkWidget*>( 1 );
    gboolean   isToplevel = TRUE;
    check( criticals( [&]() { toplevel = gtk_widget_get_toplevel( nullptr ); } ) == 1
                   && toplevel == __real_gtk_widget_get_toplevel( nullptr ),
           "gtk_widget_get_toplevel forwards" );
    check( criticals( [&]() { isToplevel = gtk_widget_is_toplevel( nullptr ); } ) == 1
                   && isToplevel == __real_gtk_widget_is_toplevel( nullptr ),
           "gtk_widget_is_toplevel forwards" );
}


void cairo( cairo_t* aCairo )
{
    cairo_matrix_t matrix;
    cairo_save( aCairo );
    cairo_translate( aCairo, 1.0, 2.0 );
    cairo_scale( aCairo, 3.0, 4.0 );
    cairo_get_matrix( aCairo, &matrix );
    check( matrix.xx == 3.0 && matrix.yy == 4.0 && matrix.x0 == 1.0 && matrix.y0 == 2.0,
           "cairo_save, cairo_translate and cairo_scale forward" );
    cairo_restore( aCairo );
    cairo_get_matrix( aCairo, &matrix );
    check( matrix.xx == 1.0 && matrix.x0 == 0.0, "cairo_restore forwards" );
    cairo_set_source_rgb( aCairo, 1.0, 0.0, 0.0 );
    cairo_paint( aCairo );
    cairo_surface_t* surface = cairo_get_target( aCairo );
    cairo_surface_flush( surface );
    const auto* pixel = reinterpret_cast<const uint32_t*>( cairo_image_surface_get_data( surface ) );
    check( pixel && ( pixel[0] & 0xffffff ) == 0xff0000, "cairo_set_source_rgb and cairo_paint forward" );
}
} // namespace


int main()
{
    // Installed once per process, before anything logs.
    g_log_set_writer_func( countingWriter, nullptr, nullptr );
    g_message( "kiplatform unix ui unarmed forwarding" );
    check( s_messages == 1, "g_log_set_writer_func forwards" );

    char dir[] = "/tmp/kiplatform-unix-ui-unarmed-XXXXXX";

    if( !mkdtemp( dir ) )
        return 2;

    s_dir = dir;
    // GLib's own GIO implementations only: no modules, no session services.
    const std::string modules = path( "no-modules" );
    mkdir( modules.c_str(), 0700 );
    setenv( "GIO_MODULE_DIR", modules.c_str(), 1 );
    setenv( "GIO_USE_VFS", "local", 1 );
    setenv( "GIO_USE_VOLUME_MONITOR", "unix", 1 );

    wxProcessServices();
    glibObjects();
    gioFiles();
    cLibrary();
    commonIo();
    libsecret();
    cairo_surface_t* surface = cairo_image_surface_create( CAIRO_FORMAT_RGB24, 4, 4 );
    cairo_t*         cr = cairo_create( surface );
    poppler( cr );
    gtkPrinting();
    cairo( cr );
    cairo_destroy( cr );
    cairo_surface_destroy( surface );

    for( const char* name : { "pages", "created", "created64", "link", "page.pdf" } )
        unlink( path( name ).c_str() );

    rmdir( modules.c_str() );
    rmdir( dir );
    std::printf( "%d checks, %d failures, %d expected criticals\n", s_checks, s_failures,
                 s_criticals );
    return s_failures == 0 ? 0 : 1;
}

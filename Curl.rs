
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

use std::os::raw::{c_char, c_int, c_long, c_void, c_uint, c_uchar, c_double};

pub const LIBCURL_COPYRIGHT: &str = \"1996 - 2022 Daniel Stenberg, <daniel@haxx.se>.\";
pub const LIBCURL_VERSION: &str = \"7.83.1-DEV\";
pub const LIBCURL_VERSION_MAJOR: i32 = 7;
pub const LIBCURL_VERSION_MINOR: i32 = 83;
pub const LIBCURL_VERSION_PATCH: i32 = 1;
pub const LIBCURL_VERSION_NUM: u32 = 0x075301;
pub const LIBCURL_TIMESTAMP: &str = \"[unreleased]\";

pub const CURL_MAX_READ_SIZE: usize = 524288;
pub const CURL_MAX_WRITE_SIZE: usize = 16384;
pub const CURL_MAX_HTTP_HEADER: usize = 100 * 1024;
pub const CURL_WRITEFUNC_PAUSE: usize = 0x10000001;
pub const CURL_READFUNC_ABORT: usize = 0x10000000;
pub const CURL_READFUNC_PAUSE: usize = 0x10000001;
pub const CURL_TRAILERFUNC_OK: c_int = 0;
pub const CURL_TRAILERFUNC_ABORT: c_int = 1;
pub const CURL_SOCKOPT_OK: c_int = 0;
pub const CURL_SOCKOPT_ERROR: c_int = 1;
pub const CURL_SOCKOPT_ALREADY_CONNECTED: c_int = 2;
pub const CURL_PROGRESSFUNC_CONTINUE: c_long = 0x10000001;
pub const CURL_HET_DEFAULT: c_long = 200;
pub const CURL_UPKEEP_INTERVAL_DEFAULT: c_long = 60000;
pub const CURL_ERROR_SIZE: usize = 256;
pub const CURL_ZERO_TERMINATED: usize = usize::MAX;

pub const CURLAUTH_NONE: c_ulong = 0;
pub const CURLAUTH_BASIC: c_ulong = 1 << 0;
pub const CURLAUTH_DIGEST: c_ulong = 1 << 1;
pub const CURLAUTH_NEGOTIATE: c_ulong = 1 << 2;
pub const CURLAUTH_GSSNEGOTIATE: c_ulong = CURLAUTH_NEGOTIATE;
pub const CURLAUTH_GSSAPI: c_ulong = CURLAUTH_NEGOTIATE;
pub const CURLAUTH_NTLM: c_ulong = 1 << 3;
pub const CURLAUTH_DIGEST_IE: c_ulong = 1 << 4;
pub const CURLAUTH_NTLM_WB: c_ulong = 1 << 5;
pub const CURLAUTH_BEARER: c_ulong = 1 << 6;
pub const CURLAUTH_AWS_SIGV4: c_ulong = 1 << 7;
pub const CURLAUTH_ONLY: c_ulong = 1 << 31;
pub const CURLAUTH_ANY: c_ulong = !CURLAUTH_DIGEST_IE;
pub const CURLAUTH_ANYSAFE: c_ulong = !(CURLAUTH_BASIC | CURLAUTH_DIGEST_IE);

pub const CURLSSH_AUTH_ANY: c_long = !0;
pub const CURLSSH_AUTH_NONE: c_long = 0;
pub const CURLSSH_AUTH_PUBLICKEY: c_long = 1 << 0;
pub const CURLSSH_AUTH_PASSWORD: c_long = 1 << 1;
pub const CURLSSH_AUTH_HOST: c_long = 1 << 2;
pub const CURLSSH_AUTH_KEYBOARD: c_long = 1 << 3;
pub const CURLSSH_AUTH_AGENT: c_long = 1 << 4;
pub const CURLSSH_AUTH_GSSAPI: c_long = 1 << 5;
pub const CURLSSH_AUTH_DEFAULT: c_long = CURLSSH_AUTH_ANY;

pub const CURLGSSAPI_DELEGATION_NONE: c_long = 0;
pub const CURLGSSAPI_DELEGATION_POLICY_FLAG: c_long = 1 << 0;
pub const CURLGSSAPI_DELEGATION_FLAG: c_long = 1 << 1;

pub const CURLSSLOPT_ALLOW_BEAST: c_long = 1 << 0;
pub const CURLSSLOPT_NO_REVOKE: c_long = 1 << 1;
pub const CURLSSLOPT_NO_PARTIALCHAIN: c_long = 1 << 2;
pub const CURLSSLOPT_REVOKE_BEST_EFFORT: c_long = 1 << 3;
pub const CURLSSLOPT_NATIVE_CA: c_long = 1 << 4;
pub const CURLSSLOPT_AUTO_CLIENT_CERT: c_long = 1 << 5;

pub const CURLHEADER_UNIFIED: c_long = 0;
pub const CURLHEADER_SEPARATE: c_long = 1 << 0;

pub const CURLALTSVC_READONLYFILE: c_long = 1 << 2;
pub const CURLALTSVC_H1: c_long = 1 << 3;
pub const CURLALTSVC_H2: c_long = 1 << 4;
pub const CURLALTSVC_H3: c_long = 1 << 5;

pub const CURLHSTS_ENABLE: c_long = 1 << 0;
pub const CURLHSTS_READONLYFILE: c_long = 1 << 1;

pub const CURLPROTO_HTTP: c_long = 1 << 0;
pub const CURLPROTO_HTTPS: c_long = 1 << 1;
pub const CURLPROTO_FTP: c_long = 1 << 2;
pub const CURLPROTO_FTPS: c_long = 1 << 3;
pub const CURLPROTO_SCP: c_long = 1 << 4;
pub const CURLPROTO_SFTP: c_long = 1 << 5;
pub const CURLPROTO_TELNET: c_long = 1 << 6;
pub const CURLPROTO_LDAP: c_long = 1 << 7;
pub const CURLPROTO_LDAPS: c_long = 1 << 8;
pub const CURLPROTO_DICT: c_long = 1 << 9;
pub const CURLPROTO_FILE: c_long = 1 << 10;
pub const CURLPROTO_TFTP: c_long = 1 << 11;
pub const CURLPROTO_IMAP: c_long = 1 << 12;
pub const CURLPROTO_IMAPS: c_long = 1 << 13;
pub const CURLPROTO_POP3: c_long = 1 << 14;
pub const CURLPROTO_POP3S: c_long = 1 << 15;
pub const CURLPROTO_SMTP: c_long = 1 << 16;
pub const CURLPROTO_SMTPS: c_long = 1 << 17;
pub const CURLPROTO_RTSP: c_long = 1 << 18;
pub const CURLPROTO_RTMP: c_long = 1 << 19;
pub const CURLPROTO_RTMPT: c_long = 1 << 20;
pub const CURLPROTO_RTMPE: c_long = 1 << 21;
pub const CURLPROTO_RTMPTE: c_long = 1 << 22;
pub const CURLPROTO_RTMPS: c_long = 1 << 23;
pub const CURLPROTO_RTMPTS: c_long = 1 << 24;
pub const CURLPROTO_GOPHER: c_long = 1 << 25;
pub const CURLPROTO_SMB: c_long = 1 << 26;
pub const CURLPROTO_SMBS: c_long = 1 << 27;
pub const CURLPROTO_MQTT: c_long = 1 << 28;
pub const CURLPROTO_GOPHERS: c_long = 1 << 29;
pub const CURLPROTO_ALL: c_long = !0;

pub const CURLOPTTYPE_LONG: c_long = 0;
pub const CURLOPTTYPE_OBJECTPOINT: c_long = 10000;
pub const CURLOPTTYPE_FUNCTIONPOINT: c_long = 20000;
pub const CURLOPTTYPE_OFF_T: c_long = 30000;
pub const CURLOPTTYPE_BLOB: c_long = 40000;

pub const CURLOPTTYPE_STRINGPOINT: c_long = CURLOPTTYPE_OBJECTPOINT;
pub const CURLOPTTYPE_SLISTPOINT: c_long = CURLOPTTYPE_OBJECTPOINT;
pub const CURLOPTTYPE_CBPOINT: c_long = CURLOPTTYPE_OBJECTPOINT;
pub const CURLOPTTYPE_VALUES: c_long = CURLOPTTYPE_LONG;

pub const CURL_IPRESOLVE_WHATEVER: c_int = 0;
pub const CURL_IPRESOLVE_V4: c_int = 1;
pub const CURL_IPRESOLVE_V6: c_int = 2;

pub const CURL_REDIR_GET_ALL: c_int = 0;
pub const CURL_REDIR_POST_301: c_int = 1;
pub const CURL_REDIR_POST_302: c_int = 2;
pub const CURL_REDIR_POST_303: c_int = 4;
pub const CURL_REDIR_POST_ALL: c_int = CURL_REDIR_POST_301 | CURL_REDIR_POST_302 | CURL_REDIR_POST_303;

pub const CURLMIMEOPT_FORMESCAPE: c_long = 1 << 0;

pub const CURL_GLOBAL_SSL: c_long = 1 << 0;
pub const CURL_GLOBAL_WIN32: c_long = 1 << 1;
pub const CURL_GLOBAL_ALL: c_long = CURL_GLOBAL_SSL | CURL_GLOBAL_WIN32;
pub const CURL_GLOBAL_NOTHING: c_long = 0;
pub const CURL_GLOBAL_DEFAULT: c_long = CURL_GLOBAL_ALL;
pub const CURL_GLOBAL_ACK_EINTR: c_long = 1 << 2;

pub const CURLPAUSE_RECV: c_int = 1 << 0;
pub const CURLPAUSE_RECV_CONT: c_int = 0;
pub const CURLPAUSE_SEND: c_int = 1 << 2;
pub const CURLPAUSE_SEND_CONT: c_int = 0;
pub const CURLPAUSE_ALL: c_int = CURLPAUSE_RECV | CURLPAUSE_SEND;
pub const CURLPAUSE_CONT: c_int = CURLPAUSE_RECV_CONT | CURLPAUSE_SEND_CONT;

pub const CURLINFO_STRING: c_int = 0x100000;
pub const CURLINFO_LONG: c_int = 0x200000;
pub const CURLINFO_DOUBLE: c_int = 0x300000;
pub const CURLINFO_SLIST: c_int = 0x400000;
pub const CURLINFO_PTR: c_int = 0x400000;
pub const CURLINFO_SOCKET: c_int = 0x500000;
pub const CURLINFO_OFF_T: c_int = 0x600000;
pub const CURLINFO_MASK: c_int = 0x0fffff;
pub const CURLINFO_TYPEMASK: c_int = 0xf00000;

pub const CURL_VERSION_IPV6: c_int = 1 << 0;
pub const CURL_VERSION_KERBEROS4: c_int = 1 << 1;
pub const CURL_VERSION_SSL: c_int = 1 << 2;
pub const CURL_VERSION_LIBZ: c_int = 1 << 3;
pub const CURL_VERSION_NTLM: c_int = 1 << 4;
pub const CURL_VERSION_GSSNEGOTIATE: c_int = 1 << 5;
pub const CURL_VERSION_DEBUG: c_int = 1 << 6;
pub const CURL_VERSION_ASYNCHDNS: c_int = 1 << 7;
pub const CURL_VERSION_SPNEGO: c_int = 1 << 8;
pub const CURL_VERSION_LARGEFILE: c_int = 1 << 9;
pub const CURL_VERSION_IDN: c_int = 1 << 10;
pub const CURL_VERSION_SSPI: c_int = 1 << 11;
pub const CURL_VERSION_CONV: c_int = 1 << 12;
pub const CURL_VERSION_CURLDEBUG: c_int = 1 << 13;
pub const CURL_VERSION_TLSAUTH_SRP: c_int = 1 << 14;
pub const CURL_VERSION_NTLM_WB: c_int = 1 << 15;
pub const CURL_VERSION_HTTP2: c_int = 1 << 16;
pub const CURL_VERSION_GSSAPI: c_int = 1 << 17;
pub const CURL_VERSION_KERBEROS5: c_int = 1 << 18;
pub const CURL_VERSION_UNIX_SOCKETS: c_int = 1 << 19;
pub const CURL_VERSION_PSL: c_int = 1 << 20;
pub const CURL_VERSION_HTTPS_PROXY: c_int = 1 << 21;
pub const CURL_VERSION_MULTI_SSL: c_int = 1 << 22;
pub const CURL_VERSION_BROTLI: c_int = 1 << 23;
pub const CURL_VERSION_ALTSVC: c_int = 1 << 24;
pub const CURL_VERSION_HTTP3: c_int = 1 << 25;
pub const CURL_VERSION_ZSTD: c_int = 1 << 26;
pub const CURL_VERSION_UNICODE: c_int = 1 << 27;
pub const CURL_VERSION_HSTS: c_int = 1 << 28;
pub const CURL_VERSION_GSASL: c_int = 1 << 29;

pub const CURLINFO_HTTP_CODE: CURLINFO = CURLINFO_RESPONSE_CODE;

pub const CURLFINFOFLAG_KNOWN_FILENAME: c_uint = 1 << 0;
pub const CURLFINFOFLAG_KNOWN_FILETYPE: c_uint = 1 << 1;
pub const CURLFINFOFLAG_KNOWN_TIME: c_uint = 1 << 2;
pub const CURLFINFOFLAG_KNOWN_PERM: c_uint = 1 << 3;
pub const CURLFINFOFLAG_KNOWN_UID: c_uint = 1 << 4;
pub const CURLFINFOFLAG_KNOWN_GID: c_uint = 1 << 5;
pub const CURLFINFOFLAG_KNOWN_SIZE: c_uint = 1 << 6;
pub const CURLFINFOFLAG_KNOWN_HLINKCOUNT: c_uint = 1 << 7;

pub const CURL_CHUNK_BGN_FUNC_OK: c_long = 0;
pub const CURL_CHUNK_BGN_FUNC_FAIL: c_long = 1;
pub const CURL_CHUNK_BGN_FUNC_SKIP: c_long = 2;

pub const CURL_CHUNK_END_FUNC_OK: c_long = 0;
pub const CURL_CHUNK_END_FUNC_FAIL: c_long = 1;

pub const CURL_FNMATCHFUNC_MATCH: c_int = 0;
pub const CURL_FNMATCHFUNC_NOMATCH: c_int = 1;
pub const CURL_FNMATCHFUNC_FAIL: c_int = 2;

pub const CURL_SEEKFUNC_OK: c_int = 0;
pub const CURL_SEEKFUNC_FAIL: c_int = 1;
pub const CURL_SEEKFUNC_CANTSEEK: c_int = 2;

pub const CURL_PREREQFUNC_OK: c_int = 0;
pub const CURL_PREREQFUNC_ABORT: c_int = 1;

pub const CURLSTS_OK: CURLSTScode = CURLSTScode::CURLSTS_OK;
pub const CURLSTS_DONE: CURLSTScode = CURLSTScode::CURLSTS_DONE;
pub const CURLSTS_FAIL: CURLSTScode = CURLSTScode::CURLSTS_FAIL;

pub const CURLSSLBACKEND_LIBRESSL: curl_sslbackend = curl_sslbackend::CURLSSLBACKEND_OPENSSL;
pub const CURLSSLBACKEND_BORINGSSL: curl_sslbackend = curl_sslbackend::CURLSSLBACKEND_OPENSSL;
pub const CURLSSLBACKEND_CYASSL: curl_sslbackend = curl_sslbackend::CURLSSLBACKEND_WOLFSSL;
pub const CURLSSLBACKEND_DARWINSSL: curl_sslbackend = curl_sslbackend::CURLSSLBACKEND_SECURETRANSPORT;

pub const CURLFTPSSL_CCC_NONE: curl_ftpccc = curl_ftpccc::CURLFTPSSL_CCC_NONE;
pub const CURLFTPSSL_CCC_PASSIVE: curl_ftpccc = curl_ftpccc::CURLFTPSSL_CCC_PASSIVE;
pub const CURLFTPSSL_CCC_ACTIVE: curl_ftpccc = curl_ftpccc::CURLFTPSSL_CCC_ACTIVE;

pub const CURLFTPAUTH_DEFAULT: curl_ftpauth = curl_ftpauth::CURLFTPAUTH_DEFAULT;
pub const CURLFTPAUTH_SSL: curl_ftpauth = curl_ftpauth::CURLFTPAUTH_SSL;
pub const CURLFTPAUTH_TLS: curl_ftpauth = curl_ftpauth::CURLFTPAUTH_TLS;

pub const CURLFTP_CREATE_DIR_NONE: curl_ftpcreatedir = curl_ftpcreatedir::CURLFTP_CREATE_DIR_NONE;
pub const CURLFTP_CREATE_DIR: curl_ftpcreatedir = curl_ftpcreatedir::CURLFTP_CREATE_DIR;
pub const CURLFTP_CREATE_DIR_RETRY: curl_ftpcreatedir = curl_ftpcreatedir::CURLFTP_CREATE_DIR_RETRY;

pub const CURLFTPMETHOD_DEFAULT: curl_ftpmethod = curl_ftpmethod::CURLFTPMETHOD_DEFAULT;
pub const CURLFTPMETHOD_MULTICWD: curl_ftpmethod = curl_ftpmethod::CURLFTPMETHOD_MULTICWD;
pub const CURLFTPMETHOD_NOCWD: curl_ftpmethod = curl_ftpmethod::CURLFTPMETHOD_NOCWD;
pub const CURLFTPMETHOD_SINGLECWD: curl_ftpmethod = curl_ftpmethod::CURLFTPMETHOD_SINGLECWD;

pub const CURL_HTTP_VERSION_2: c_int = CURL_HTTP_VERSION_2_0;

pub const CURLOPT_RTSPHEADER: CURLoption = CURLoption::CURLOPT_HTTPHEADER;
pub const CURLOPT_PROGRESSDATA: CURLoption = CURLoption::CURLOPT_XFERINFODATA;
pub const CURLOPT_SERVER_RESPONSE_TIMEOUT: CURLoption = CURLoption::CURLOPT_FTP_RESPONSE_TIMEOUT;

pub const CURLFTPSSL_NONE: curl_usessl = curl_usessl::CURLUSESSL_NONE;
pub const CURLFTPSSL_TRY: curl_usessl = curl_usessl::CURLUSESSL_TRY;
pub const CURLFTPSSL_CONTROL: curl_usessl = curl_usessl::CURLUSESSL_CONTROL;
pub const CURLFTPSSL_ALL: curl_usessl = curl_usessl::CURLUSESSL_ALL;

pub const CURLOPT_ENCODING: CURLoption = CURLoption::CURLOPT_ACCEPT_ENCODING;

pub type c_ulong = std::os::raw::c_ulong;
pub type c_ushort = std::os::raw::c_ushort;

pub type curl_off_t = i64;
pub type curl_socklen_t = u32;

#[cfg(windows)]
pub type curl_socket_t = usize;
#[cfg(not(windows))]
pub type curl_socket_t = c_int;

#[cfg(windows)]
pub const CURL_SOCKET_BAD: curl_socket_t = !0;
#[cfg(not(windows))]
pub const CURL_SOCKET_BAD: curl_socket_t = -1;

#[repr(C)]
pub struct Curl_easy {
    _private: [u8; 0],
}

#[repr(C)]
pub struct Curl_share {
    _private: [u8; 0],
}

pub type CURL = Curl_easy;
pub type CURLSH = Curl_share;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_sslbackend {
    CURLSSLBACKEND_NONE = 0,
    CURLSSLBACKEND_OPENSSL = 1,
    CURLSSLBACKEND_GNUTLS = 2,
    CURLSSLBACKEND_NSS = 3,
    CURLSSLBACKEND_OBSOLETE4 = 4,
    CURLSSLBACKEND_GSKIT = 5,
    CURLSSLBACKEND_POLARSSL = 6,
    CURLSSLBACKEND_WOLFSSL = 7,
    CURLSSLBACKEND_SCHANNEL = 8,
    CURLSSLBACKEND_SECURETRANSPORT = 9,
    CURLSSLBACKEND_AXTLS = 10,
    CURLSSLBACKEND_MBEDTLS = 11,
    CURLSSLBACKEND_MESALINK = 12,
    CURLSSLBACKEND_BEARSSL = 13,
    CURLSSLBACKEND_RUSTLS = 14,
}

#[repr(C)]
pub struct curl_httppost {
    pub next: *mut curl_httppost,
    pub name: *mut c_char,
    pub namelength: c_long,
    pub contents: *mut c_char,
    pub contentslength: c_long,
    pub buffer: *mut c_char,
    pub bufferlength: c_long,
    pub contenttype: *mut c_char,
    pub contentheader: *mut curl_slist,
    pub more: *mut curl_httppost,
    pub flags: c_long,
    pub showfilename: *mut c_char,
    pub userp: *mut c_void,
    pub contentlen: curl_off_t,
}

pub const CURL_HTTPPOST_FILENAME: c_long = 1 << 0;
pub const CURL_HTTPPOST_READFILE: c_long = 1 << 1;
pub const CURL_HTTPPOST_PTRNAME: c_long = 1 << 2;
pub const CURL_HTTPPOST_PTRCONTENTS: c_long = 1 << 3;
pub const CURL_HTTPPOST_BUFFER: c_long = 1 << 4;
pub const CURL_HTTPPOST_PTRBUFFER: c_long = 1 << 5;
pub const CURL_HTTPPOST_CALLBACK: c_long = 1 << 6;
pub const CURL_HTTPPOST_LARGE: c_long = 1 << 7;

pub type curl_progress_callback = Option<
    unsafe extern \"C\" fn(
        clientp: *mut c_void,
        dltotal: c_double,
        dlnow: c_double,
        ultotal: c_double,
        ulnow: c_double,
    ) -> c_int,
>;

pub type curl_xferinfo_callback = Option<
    unsafe extern \"C\" fn(
        clientp: *mut c_void,
        dltotal: curl_off_t,
        dlnow: curl_off_t,
        ultotal: curl_off_t,
        ulnow: curl_off_t,
    ) -> c_int,
>;

pub type curl_write_callback = Option<
    unsafe extern \"C\" fn(
        buffer: *mut c_char,
        size: usize,
        nitems: usize,
        outstream: *mut c_void,
    ) -> usize,
>;

pub type curl_resolver_start_callback = Option<
    unsafe extern \"C\" fn(
        resolver_state: *mut c_void,
        reserved: *mut c_void,
        userdata: *mut c_void,
    ) -> c_int,
>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curlfiletype {
    CURLFILETYPE_FILE = 0,
    CURLFILETYPE_DIRECTORY,
    CURLFILETYPE_SYMLINK,
    CURLFILETYPE_DEVICE_BLOCK,
    CURLFILETYPE_DEVICE_CHAR,
    CURLFILETYPE_NAMEDPIPE,
    CURLFILETYPE_SOCKET,
    CURLFILETYPE_DOOR,
    CURLFILETYPE_UNKNOWN,
}

#[repr(C)]
pub struct curl_fileinfo_strings {
    pub time: *mut c_char,
    pub perm: *mut c_char,
    pub user: *mut c_char,
    pub group: *mut c_char,
    pub target: *mut c_char,
}

#[repr(C)]
pub struct curl_fileinfo {
    pub filename: *mut c_char,
    pub filetype: curlfiletype,
    pub time: libc::time_t,
    pub perm: c_uint,
    pub uid: c_int,
    pub gid: c_int,
    pub size: curl_off_t,
    pub hardlinks: c_long,
    pub strings: curl_fileinfo_strings,
    pub flags: c_uint,
    pub b_data: *mut c_char,
    pub b_size: usize,
    pub b_used: usize,
}

pub type curl_chunk_bgn_callback = Option<
    unsafe extern \"C\" fn(
        transfer_info: *const c_void,
        ptr: *mut c_void,
        remains: c_int,
    ) -> c_long,
>;

pub type curl_chunk_end_callback = Option<unsafe extern \"C\" fn(ptr: *mut c_void) -> c_long>;

pub type curl_fnmatch_callback = Option<
    unsafe extern \"C\" fn(
        ptr: *mut c_void,
        pattern: *const c_char,
        string: *const c_char,
    ) -> c_int,
>;

pub type curl_seek_callback = Option<
    unsafe extern \"C\" fn(instream: *mut c_void, offset: curl_off_t, origin: c_int) -> c_int,
>;

pub type curl_read_callback = Option<
    unsafe extern \"C\" fn(
        buffer: *mut c_char,
        size: usize,
        nitems: usize,
        instream: *mut c_void,
    ) -> usize,
>;

pub type curl_trailer_callback =
    Option<unsafe extern \"C\" fn(list: *mut *mut curl_slist, userdata: *mut c_void) -> c_int>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curlsocktype {
    CURLSOCKTYPE_IPCXN,
    CURLSOCKTYPE_ACCEPT,
    CURLSOCKTYPE_LAST,
}

pub type curl_sockopt_callback = Option<
    unsafe extern \"C\" fn(
        clientp: *mut c_void,
        curlfd: curl_socket_t,
        purpose: curlsocktype,
    ) -> c_int,
>;

#[repr(C)]
pub struct curl_sockaddr {
    pub family: c_int,
    pub socktype: c_int,
    pub protocol: c_int,
    pub addrlen: c_uint,
    pub addr: libc::sockaddr,
}

pub type curl_opensocket_callback = Option<
    unsafe extern \"C\" fn(
        clientp: *mut c_void,
        purpose: curlsocktype,
        address: *mut curl_sockaddr,
    ) -> curl_socket_t,
>;

pub type curl_closesocket_callback =
    Option<unsafe extern \"C\" fn(clientp: *mut c_void, item: curl_socket_t) -> c_int>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curlioerr {
    CURLIOE_OK,
    CURLIOE_UNKNOWNCMD,
    CURLIOE_FAILRESTART,
    CURLIOE_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curliocmd {
    CURLIOCMD_NOP,
    CURLIOCMD_RESTARTREAD,
    CURLIOCMD_LAST,
}

pub type curl_ioctl_callback = Option<
    unsafe extern \"C\" fn(handle: *mut CURL, cmd: c_int, clientp: *mut c_void) -> curlioerr,
>;

pub type curl_malloc_callback = Option<unsafe extern \"C\" fn(size: usize) -> *mut c_void>;
pub type curl_free_callback = Option<unsafe extern \"C\" fn(ptr: *mut c_void)>;
pub type curl_realloc_callback =
    Option<unsafe extern \"C\" fn(ptr: *mut c_void, size: usize) -> *mut c_void>;
pub type curl_strdup_callback = Option<unsafe extern \"C\" fn(str: *const c_char) -> *mut c_char>;
pub type curl_calloc_callback =
    Option<unsafe extern \"C\" fn(nmemb: usize, size: usize) -> *mut c_void>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_infotype {
    CURLINFO_TEXT = 0,
    CURLINFO_HEADER_IN,
    CURLINFO_HEADER_OUT,
    CURLINFO_DATA_IN,
    CURLINFO_DATA_OUT,
    CURLINFO_SSL_DATA_IN,
    CURLINFO_SSL_DATA_OUT,
    CURLINFO_END,
}

pub type curl_debug_callback = Option<
    unsafe extern \"C\" fn(
        handle: *mut CURL,
        type_: curl_infotype,
        data: *mut c_char,
        size: usize,
        userptr: *mut c_void,
    ) -> c_int,
>;

pub type curl_prereq_callback = Option<
    unsafe extern \"C\" fn(
        clientp: *mut c_void,
        conn_primary_ip: *mut c_char,
        conn_local_ip: *mut c_char,
        conn_primary_port: c_int,
        conn_local_port: c_int,
    ) -> c_int,
>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLcode {
    CURLE_OK = 0,
    CURLE_UNSUPPORTED_PROTOCOL,
    CURLE_FAILED_INIT,
    CURLE_URL_MALFORMAT,
    CURLE_NOT_BUILT_IN,
    CURLE_COULDNT_RESOLVE_PROXY,
    CURLE_COULDNT_RESOLVE_HOST,
    CURLE_COULDNT_CONNECT,
    CURLE_WEIRD_SERVER_REPLY,
    CURLE_REMOTE_ACCESS_DENIED,
    CURLE_FTP_ACCEPT_FAILED,
    CURLE_FTP_WEIRD_PASS_REPLY,
    CURLE_FTP_ACCEPT_TIMEOUT,
    CURLE_FTP_WEIRD_PASV_REPLY,
    CURLE_FTP_WEIRD_227_FORMAT,
    CURLE_FTP_CANT_GET_HOST,
    CURLE_HTTP2,
    CURLE_FTP_COULDNT_SET_TYPE,
    CURLE_PARTIAL_FILE,
    CURLE_FTP_COULDNT_RETR_FILE,
    CURLE_OBSOLETE20,
    CURLE_QUOTE_ERROR,
    CURLE_HTTP_RETURNED_ERROR,
    CURLE_WRITE_ERROR,
    CURLE_OBSOLETE24,
    CURLE_UPLOAD_FAILED,
    CURLE_READ_ERROR,
    CURLE_OUT_OF_MEMORY,
    CURLE_OPERATION_TIMEDOUT,
    CURLE_OBSOLETE29,
    CURLE_FTP_PORT_FAILED,
    CURLE_FTP_COULDNT_USE_REST,
    CURLE_OBSOLETE32,
    CURLE_RANGE_ERROR,
    CURLE_HTTP_POST_ERROR,
    CURLE_SSL_CONNECT_ERROR,
    CURLE_BAD_DOWNLOAD_RESUME,
    CURLE_FILE_COULDNT_READ_FILE,
    CURLE_LDAP_CANNOT_BIND,
    CURLE_LDAP_SEARCH_FAILED,
    CURLE_OBSOLETE40,
    CURLE_FUNCTION_NOT_FOUND,
    CURLE_ABORTED_BY_CALLBACK,
    CURLE_BAD_FUNCTION_ARGUMENT,
    CURLE_OBSOLETE44,
    CURLE_INTERFACE_FAILED,
    CURLE_OBSOLETE46,
    CURLE_TOO_MANY_REDIRECTS,
    CURLE_UNKNOWN_OPTION,
    CURLE_SETOPT_OPTION_SYNTAX,
    CURLE_OBSOLETE50,
    CURLE_OBSOLETE51,
    CURLE_GOT_NOTHING,
    CURLE_SSL_ENGINE_NOTFOUND,
    CURLE_SSL_ENGINE_SETFAILED,
    CURLE_SEND_ERROR,
    CURLE_RECV_ERROR,
    CURLE_OBSOLETE57,
    CURLE_SSL_CERTPROBLEM,
    CURLE_SSL_CIPHER,
    CURLE_PEER_FAILED_VERIFICATION,
    CURLE_BAD_CONTENT_ENCODING,
    CURLE_OBSOLETE62,
    CURLE_FILESIZE_EXCEEDED,
    CURLE_USE_SSL_FAILED,
    CURLE_SEND_FAIL_REWIND,
    CURLE_SSL_ENGINE_INITFAILED,
    CURLE_LOGIN_DENIED,
    CURLE_TFTP_NOTFOUND,
    CURLE_TFTP_PERM,
    CURLE_REMOTE_DISK_FULL,
    CURLE_TFTP_ILLEGAL,
    CURLE_TFTP_UNKNOWNID,
    CURLE_REMOTE_FILE_EXISTS,
    CURLE_TFTP_NOSUCHUSER,
    CURLE_CONV_FAILED,
    CURLE_OBSOLETE76,
    CURLE_SSL_CACERT_BADFILE,
    CURLE_REMOTE_FILE_NOT_FOUND,
    CURLE_SSH,
    CURLE_SSL_SHUTDOWN_FAILED,
    CURLE_AGAIN,
    CURLE_SSL_CRL_BADFILE,
    CURLE_SSL_ISSUER_ERROR,
    CURLE_FTP_PRET_FAILED,
    CURLE_RTSP_CSEQ_ERROR,
    CURLE_RTSP_SESSION_ERROR,
    CURLE_FTP_BAD_FILE_LIST,
    CURLE_CHUNK_FAILED,
    CURLE_NO_CONNECTION_AVAILABLE,
    CURLE_SSL_PINNEDPUBKEYNOTMATCH,
    CURLE_SSL_INVALIDCERTSTATUS,
    CURLE_HTTP2_STREAM,
    CURLE_RECURSIVE_API_CALL,
    CURLE_AUTH_ERROR,
    CURLE_HTTP3,
    CURLE_QUIC_CONNECT_ERROR,
    CURLE_PROXY,
    CURLE_SSL_CLIENTCERT,
    CURL_LAST,
}

pub const CURLE_OBSOLETE16: CURLcode = CURLcode::CURLE_HTTP2;
pub const CURLE_OBSOLETE10: CURLcode = CURLcode::CURLE_FTP_ACCEPT_FAILED;
pub const CURLE_OBSOLETE12: CURLcode = CURLcode::CURLE_FTP_ACCEPT_TIMEOUT;
pub const CURLE_FTP_WEIRD_SERVER_REPLY: CURLcode = CURLcode::CURLE_WEIRD_SERVER_REPLY;
pub const CURLE_SSL_CACERT: CURLcode = CURLcode::CURLE_PEER_FAILED_VERIFICATION;
pub const CURLE_UNKNOWN_TELNET_OPTION: CURLcode = CURLcode::CURLE_UNKNOWN_OPTION;
pub const CURLE_TELNET_OPTION_SYNTAX: CURLcode = CURLcode::CURLE_SETOPT_OPTION_SYNTAX;
pub const CURLE_SSL_PEER_CERTIFICATE: CURLcode = CURLcode::CURLE_PEER_FAILED_VERIFICATION;
pub const CURLE_OBSOLETE: CURLcode = CURLcode::CURLE_OBSOLETE50;
pub const CURLE_BAD_PASSWORD_ENTERED: CURLcode = CURLcode::CURLE_OBSOLETE46;
pub const CURLE_BAD_CALLING_ORDER: CURLcode = CURLcode::CURLE_OBSOLETE44;
pub const CURLE_FTP_USER_PASSWORD_INCORRECT: CURLcode = CURLcode::CURLE_OBSOLETE10;
pub const CURLE_FTP_CANT_RECONNECT: CURLcode = CURLcode::CURLE_OBSOLETE16;
pub const CURLE_FTP_COULDNT_GET_SIZE: CURLcode = CURLcode::CURLE_OBSOLETE32;
pub const CURLE_FTP_COULDNT_SET_ASCII: CURLcode = CURLcode::CURLE_OBSOLETE29;
pub const CURLE_FTP_WEIRD_USER_REPLY: CURLcode = CURLcode::CURLE_OBSOLETE12;
pub const CURLE_FTP_WRITE_ERROR: CURLcode = CURLcode::CURLE_OBSOLETE20;
pub const CURLE_LIBRARY_NOT_FOUND: CURLcode = CURLcode::CURLE_OBSOLETE40;
pub const CURLE_MALFORMAT_USER: CURLcode = CURLcode::CURLE_OBSOLETE24;
pub const CURLE_SHARE_IN_USE: CURLcode = CURLcode::CURLE_OBSOLETE57;
pub const CURLE_URL_MALFORMAT_USER: CURLcode = CURLcode::CURLE_NOT_BUILT_IN;
pub const CURLE_FTP_ACCESS_DENIED: CURLcode = CURLcode::CURLE_REMOTE_ACCESS_DENIED;
pub const CURLE_FTP_COULDNT_SET_BINARY: CURLcode = CURLcode::CURLE_FTP_COULDNT_SET_TYPE;
pub const CURLE_FTP_QUOTE_ERROR: CURLcode = CURLcode::CURLE_QUOTE_ERROR;
pub const CURLE_TFTP_DISKFULL: CURLcode = CURLcode::CURLE_REMOTE_DISK_FULL;
pub const CURLE_TFTP_EXISTS: CURLcode = CURLcode::CURLE_REMOTE_FILE_EXISTS;
pub const CURLE_HTTP_RANGE_ERROR: CURLcode = CURLcode::CURLE_RANGE_ERROR;
pub const CURLE_FTP_SSL_FAILED: CURLcode = CURLcode::CURLE_USE_SSL_FAILED;
pub const CURLE_OPERATION_TIMEOUTED: CURLcode = CURLcode::CURLE_OPERATION_TIMEDOUT;
pub const CURLE_HTTP_NOT_FOUND: CURLcode = CURLcode::CURLE_HTTP_RETURNED_ERROR;
pub const CURLE_HTTP_PORT_FAILED: CURLcode = CURLcode::CURLE_INTERFACE_FAILED;
pub const CURLE_FTP_COULDNT_STOR_FILE: CURLcode = CURLcode::CURLE_UPLOAD_FAILED;
pub const CURLE_FTP_PARTIAL_FILE: CURLcode = CURLcode::CURLE_PARTIAL_FILE;
pub const CURLE_FTP_BAD_DOWNLOAD_RESUME: CURLcode = CURLcode::CURLE_BAD_DOWNLOAD_RESUME;
pub const CURLE_LDAP_INVALID_URL: CURLcode = CURLcode::CURLE_OBSOLETE62;
pub const CURLE_CONV_REQD: CURLcode = CURLcode::CURLE_OBSOLETE76;
pub const CURLE_ALREADY_COMPLETE: CURLcode = CURLcode::CURL_LAST;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLproxycode {
    CURLPX_OK,
    CURLPX_BAD_ADDRESS_TYPE,
    CURLPX_BAD_VERSION,
    CURLPX_CLOSED,
    CURLPX_GSSAPI,
    CURLPX_GSSAPI_PERMSG,
    CURLPX_GSSAPI_PROTECTION,
    CURLPX_IDENTD,
    CURLPX_IDENTD_DIFFER,
    CURLPX_LONG_HOSTNAME,
    CURLPX_LONG_PASSWD,
    CURLPX_LONG_USER,
    CURLPX_NO_AUTH,
    CURLPX_RECV_ADDRESS,
    CURLPX_RECV_AUTH,
    CURLPX_RECV_CONNECT,
    CURLPX_RECV_REQACK,
    CURLPX_REPLY_ADDRESS_TYPE_NOT_SUPPORTED,
    CURLPX_REPLY_COMMAND_NOT_SUPPORTED,
    CURLPX_REPLY_CONNECTION_REFUSED,
    CURLPX_REPLY_GENERAL_SERVER_FAILURE,
    CURLPX_REPLY_HOST_UNREACHABLE,
    CURLPX_REPLY_NETWORK_UNREACHABLE,
    CURLPX_REPLY_NOT_ALLOWED,
    CURLPX_REPLY_TTL_EXPIRED,
    CURLPX_REPLY_UNASSIGNED,
    CURLPX_REQUEST_FAILED,
    CURLPX_RESOLVE_HOST,
    CURLPX_SEND_AUTH,
    CURLPX_SEND_CONNECT,
    CURLPX_SEND_REQUEST,
    CURLPX_UNKNOWN_FAIL,
    CURLPX_UNKNOWN_MODE,
    CURLPX_USER_REJECTED,
    CURLPX_LAST,
}

pub type curl_conv_callback =
    Option<unsafe extern \"C\" fn(buffer: *mut c_char, length: usize) -> CURLcode>;

pub type curl_ssl_ctx_callback = Option<
    unsafe extern \"C\" fn(curl: *mut CURL, ssl_ctx: *mut c_void, userptr: *mut c_void) -> CURLcode,
>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_proxytype {
    CURLPROXY_HTTP = 0,
    CURLPROXY_HTTP_1_0 = 1,
    CURLPROXY_HTTPS = 2,
    CURLPROXY_SOCKS4 = 4,
    CURLPROXY_SOCKS5 = 5,
    CURLPROXY_SOCKS4A = 6,
    CURLPROXY_SOCKS5_HOSTNAME = 7,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_khtype {
    CURLKHTYPE_UNKNOWN,
    CURLKHTYPE_RSA1,
    CURLKHTYPE_RSA,
    CURLKHTYPE_DSS,
    CURLKHTYPE_ECDSA,
    CURLKHTYPE_ED25519,
}

#[repr(C)]
pub struct curl_khkey {
    pub key: *const c_char,
    pub len: usize,
    pub keytype: curl_khtype,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_khstat {
    CURLKHSTAT_FINE_ADD_TO_FILE,
    CURLKHSTAT_FINE,
    CURLKHSTAT_REJECT,
    CURLKHSTAT_DEFER,
    CURLKHSTAT_FINE_REPLACE,
    CURLKHSTAT_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_khmatch {
    CURLKHMATCH_OK,
    CURLKHMATCH_MISMATCH,
    CURLKHMATCH_MISSING,
    CURLKHMATCH_LAST,
}

pub type curl_sshkeycallback = Option<
    unsafe extern \"C\" fn(
        easy: *mut CURL,
        knownkey: *const curl_khkey,
        foundkey: *const curl_khkey,
        match_: curl_khmatch,
        clientp: *mut c_void,
    ) -> c_int,
>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_usessl {
    CURLUSESSL_NONE,
    CURLUSESSL_TRY,
    CURLUSESSL_CONTROL,
    CURLUSESSL_ALL,
    CURLUSESSL_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_ftpccc {
    CURLFTPSSL_CCC_NONE,
    CURLFTPSSL_CCC_PASSIVE,
    CURLFTPSSL_CCC_ACTIVE,
    CURLFTPSSL_CCC_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_ftpauth {
    CURLFTPAUTH_DEFAULT,
    CURLFTPAUTH_SSL,
    CURLFTPAUTH_TLS,
    CURLFTPAUTH_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_ftpcreatedir {
    CURLFTP_CREATE_DIR_NONE,
    CURLFTP_CREATE_DIR,
    CURLFTP_CREATE_DIR_RETRY,
    CURLFTP_CREATE_DIR_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_ftpmethod {
    CURLFTPMETHOD_DEFAULT,
    CURLFTPMETHOD_MULTICWD,
    CURLFTPMETHOD_NOCWD,
    CURLFTPMETHOD_SINGLECWD,
    CURLFTPMETHOD_LAST,
}

#[repr(C)]
pub struct curl_hstsentry {
    pub name: *mut c_char,
    pub namelen: usize,
    pub includeSubDomains: c_uint,
    pub expire: [c_char; 18],
}

#[repr(C)]
pub struct curl_index {
    pub index: usize,
    pub total: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLSTScode {
    CURLSTS_OK,
    CURLSTS_DONE,
    CURLSTS_FAIL,
}

pub type curl_hstsread_callback = Option<
    unsafe extern \"C\" fn(
        easy: *mut CURL,
        e: *mut curl_hstsentry,
        userp: *mut c_void,
    ) -> CURLSTScode,
>;

pub type curl_hstswrite_callback = Option<
    unsafe extern \"C\" fn(
        easy: *mut CURL,
        e: *mut curl_hstsentry,
        i: *mut curl_index,
        userp: *mut c_void,
    ) -> CURLSTScode,
>;

pub const CURL_HTTP_VERSION_NONE: c_int = 0;
pub const CURL_HTTP_VERSION_1_0: c_int = 1;
pub const CURL_HTTP_VERSION_1_1: c_int = 2;
pub const CURL_HTTP_VERSION_2_0: c_int = 3;
pub const CURL_HTTP_VERSION_2TLS: c_int = 4;
pub const CURL_HTTP_VERSION_2_PRIOR_KNOWLEDGE: c_int = 5;
pub const CURL_HTTP_VERSION_3: c_int = 30;
pub const CURL_HTTP_VERSION_LAST: c_int = 31;

pub const CURL_RTSPREQ_NONE: c_int = 0;
pub const CURL_RTSPREQ_OPTIONS: c_int = 1;
pub const CURL_RTSPREQ_DESCRIBE: c_int = 2;
pub const CURL_RTSPREQ_ANNOUNCE: c_int = 3;
pub const CURL_RTSPREQ_SETUP: c_int = 4;
pub const CURL_RTSPREQ_PLAY: c_int = 5;
pub const CURL_RTSPREQ_PAUSE: c_int = 6;
pub const CURL_RTSPREQ_TEARDOWN: c_int = 7;
pub const CURL_RTSPREQ_GET_PARAMETER: c_int = 8;
pub const CURL_RTSPREQ_SET_PARAMETER: c_int = 9;
pub const CURL_RTSPREQ_RECORD: c_int = 10;
pub const CURL_RTSPREQ_RECEIVE: c_int = 11;
pub const CURL_RTSPREQ_LAST: c_int = 12;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURL_NETRC_OPTION {
    CURL_NETRC_IGNORED,
    CURL_NETRC_OPTIONAL,
    CURL_NETRC_REQUIRED,
    CURL_NETRC_LAST,
}

pub const CURL_SSLVERSION_DEFAULT: c_int = 0;
pub const CURL_SSLVERSION_TLSv1: c_int = 1;
pub const CURL_SSLVERSION_SSLv2: c_int = 2;
pub const CURL_SSLVERSION_SSLv3: c_int = 3;
pub const CURL_SSLVERSION_TLSv1_0: c_int = 4;
pub const CURL_SSLVERSION_TLSv1_1: c_int = 5;
pub const CURL_SSLVERSION_TLSv1_2: c_int = 6;
pub const CURL_SSLVERSION_TLSv1_3: c_int = 7;
pub const CURL_SSLVERSION_LAST: c_int = 8;

pub const CURL_SSLVERSION_MAX_NONE: c_int = 0;
pub const CURL_SSLVERSION_MAX_DEFAULT: c_int = CURL_SSLVERSION_TLSv1 << 16;
pub const CURL_SSLVERSION_MAX_TLSv1_0: c_int = CURL_SSLVERSION_TLSv1_0 << 16;
pub const CURL_SSLVERSION_MAX_TLSv1_1: c_int = CURL_SSLVERSION_TLSv1_1 << 16;
pub const CURL_SSLVERSION_MAX_TLSv1_2: c_int = CURL_SSLVERSION_TLSv1_2 << 16;
pub const CURL_SSLVERSION_MAX_TLSv1_3: c_int = CURL_SSLVERSION_TLSv1_3 << 16;
pub const CURL_SSLVERSION_MAX_LAST: c_int = CURL_SSLVERSION_LAST << 16;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURL_TLSAUTH {
    CURL_TLSAUTH_NONE,
    CURL_TLSAUTH_SRP,
    CURL_TLSAUTH_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_TimeCond {
    CURL_TIMECOND_NONE,
    CURL_TIMECOND_IFMODSINCE,
    CURL_TIMECOND_IFUNMODSINCE,
    CURL_TIMECOND_LASTMOD,
    CURL_TIMECOND_LAST,
}

#[repr(C)]
pub struct curl_mime {
    _private: [u8; 0],
}

#[repr(C)]
pub struct curl_mimepart {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLformoption {
    CURLFORM_NOTHING,
    CURLFORM_COPYNAME,
    CURLFORM_PTRNAME,
    CURLFORM_NAMELENGTH,
    CURLFORM_COPYCONTENTS,
    CURLFORM_PTRCONTENTS,
    CURLFORM_CONTENTSLENGTH,
    CURLFORM_FILECONTENT,
    CURLFORM_ARRAY,
    CURLFORM_OBSOLETE,
    CURLFORM_FILE,
    CURLFORM_BUFFER,
    CURLFORM_BUFFERPTR,
    CURLFORM_BUFFERLENGTH,
    CURLFORM_CONTENTTYPE,
    CURLFORM_CONTENTHEADER,
    CURLFORM_FILENAME,
    CURLFORM_END,
    CURLFORM_OBSOLETE2,
    CURLFORM_STREAM,
    CURLFORM_CONTENTLEN,
    CURLFORM_LASTENTRY,
}

#[repr(C)]
pub struct curl_forms {
    pub option: CURLformoption,
    pub value: *const c_char,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLFORMcode {
    CURL_FORMADD_OK,
    CURL_FORMADD_MEMORY,
    CURL_FORMADD_OPTION_TWICE,
    CURL_FORMADD_NULL,
    CURL_FORMADD_UNKNOWN_OPTION,
    CURL_FORMADD_INCOMPLETE,
    CURL_FORMADD_ILLEGAL_ARRAY,
    CURL_FORMADD_DISABLED,
    CURL_FORMADD_LAST,
}

pub type curl_formget_callback =
    Option<unsafe extern \"C\" fn(arg: *mut c_void, buf: *const c_char, len: usize) -> usize>;

#[repr(C)]
pub struct curl_slist {
    pub data: *mut c_char,
    pub next: *mut curl_slist,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_closepolicy {
    CURLCLOSEPOLICY_NONE,
    CURLCLOSEPOLICY_OLDEST,
    CURLCLOSEPOLICY_LEAST_RECENTLY_USED,
    CURLCLOSEPOLICY_LEAST_TRAFFIC,
    CURLCLOSEPOLICY_SLOWEST,
    CURLCLOSEPOLICY_CALLBACK,
    CURLCLOSEPOLICY_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_lock_data {
    CURL_LOCK_DATA_NONE = 0,
    CURL_LOCK_DATA_SHARE,
    CURL_LOCK_DATA_COOKIE,
    CURL_LOCK_DATA_DNS,
    CURL_LOCK_DATA_SSL_SESSION,
    CURL_LOCK_DATA_CONNECT,
    CURL_LOCK_DATA_PSL,
    CURL_LOCK_DATA_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum curl_lock_access {
    CURL_LOCK_ACCESS_NONE = 0,
    CURL_LOCK_ACCESS_SHARED = 1,
    CURL_LOCK_ACCESS_SINGLE = 2,
    CURL_LOCK_ACCESS_LAST,
}

pub type curl_lock_function = Option<
    unsafe extern \"C\" fn(
        handle: *mut CURL,
        data: curl_lock_data,
        locktype: curl_lock_access,
        userptr: *mut c_void,
    ),
>;

pub type curl_unlock_function =
    Option<unsafe extern \"C\" fn(handle: *mut CURL, data: curl_lock_data, userptr: *mut c_void)>;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLSHcode {
    CURLSHE_OK,
    CURLSHE_BAD_OPTION,
    CURLSHE_IN_USE,
    CURLSHE_INVALID,
    CURLSHE_NOMEM,
    CURLSHE_NOT_BUILT_IN,
    CURLSHE_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLSHoption {
    CURLSHOPT_NONE,
    CURLSHOPT_SHARE,
    CURLSHOPT_UNSHARE,
    CURLSHOPT_LOCKFUNC,
    CURLSHOPT_UNLOCKFUNC,
    CURLSHOPT_USERDATA,
    CURLSHOPT_LAST,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLversion {
    CURLVERSION_FIRST,
    CURLVERSION_SECOND,
    CURLVERSION_THIRD,
    CURLVERSION_FOURTH,
    CURLVERSION_FIFTH,
    CURLVERSION_SIXTH,
    CURLVERSION_SEVENTH,
    CURLVERSION_EIGHTH,
    CURLVERSION_NINTH,
    CURLVERSION_TENTH,
    CURLVERSION_LAST,
}

pub const CURLVERSION_NOW: CURLversion = CURLversion::CURLVERSION_TENTH;

#[repr(C)]
pub struct curl_version_info_data {
    pub age: CURLversion,
    pub version: *const c_char,
    pub version_num: c_uint,
    pub host: *const c_char,
    pub features: c_int,
    pub ssl_version: *const c_char,
    pub ssl_version_num: c_long,
    pub libz_version: *const c_char,
    pub protocols: *const *const c_char,
    pub ares: *const c_char,
    pub ares_num: c_int,
    pub libidn: *const c_char,
    pub iconv_ver_num: c_int,
    pub libssh_version: *const c_char,
    pub brotli_ver_num: c_uint,
    pub brotli_version: *const c_char,
    pub nghttp2_ver_num: c_uint,
    pub nghttp2_version: *const c_char,
    pub quic_version: *const c_char,
    pub cainfo: *const c_char,
    pub capath: *const c_char,
    pub zstd_ver_num: c_uint,
    pub zstd_version: *const c_char,
    pub hyper_version: *const c_char,
    pub gsasl_version: *const c_char,
}

#[repr(C)]
pub struct curl_certinfo {
    pub num_of_certs: c_int,
    pub certinfo: *mut *mut curl_slist,
}

#[repr(C)]
pub struct curl_tlssessioninfo {
    pub backend: curl_sslbackend,
    pub internals: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLINFO {
    CURLINFO_NONE = 0,
    CURLINFO_EFFECTIVE_URL = CURLINFO_STRING + 1,
    CURLINFO_RESPONSE_CODE = CURLINFO_LONG + 2,
    CURLINFO_TOTAL_TIME = CURLINFO_DOUBLE + 3,
    CURLINFO_NAMELOOKUP_TIME = CURLINFO_DOUBLE + 4,
    CURLINFO_CONNECT_TIME = CURLINFO_DOUBLE + 5,
    CURLINFO_PRETRANSFER_TIME = CURLINFO_DOUBLE + 6,
    CURLINFO_SIZE_UPLOAD = CURLINFO_DOUBLE + 7,
    CURLINFO_SIZE_UPLOAD_T = CURLINFO_OFF_T + 7,
    CURLINFO_SIZE_DOWNLOAD = CURLINFO_DOUBLE + 8,
    CURLINFO_SIZE_DOWNLOAD_T = CURLINFO_OFF_T + 8,
    CURLINFO_SPEED_DOWNLOAD = CURLINFO_DOUBLE + 9,
    CURLINFO_SPEED_DOWNLOAD_T = CURLINFO_OFF_T + 9,
    CURLINFO_SPEED_UPLOAD = CURLINFO_DOUBLE + 10,
    CURLINFO_SPEED_UPLOAD_T = CURLINFO_OFF_T + 10,
    CURLINFO_HEADER_SIZE = CURLINFO_LONG + 11,
    CURLINFO_REQUEST_SIZE = CURLINFO_LONG + 12,
    CURLINFO_SSL_VERIFYRESULT = CURLINFO_LONG + 13,
    CURLINFO_FILETIME = CURLINFO_LONG + 14,
    CURLINFO_FILETIME_T = CURLINFO_OFF_T + 14,
    CURLINFO_CONTENT_LENGTH_DOWNLOAD = CURLINFO_DOUBLE + 15,
    CURLINFO_CONTENT_LENGTH_DOWNLOAD_T = CURLINFO_OFF_T + 15,
    CURLINFO_CONTENT_LENGTH_UPLOAD = CURLINFO_DOUBLE + 16,
    CURLINFO_CONTENT_LENGTH_UPLOAD_T = CURLINFO_OFF_T + 16,
    CURLINFO_STARTTRANSFER_TIME = CURLINFO_DOUBLE + 17,
    CURLINFO_CONTENT_TYPE = CURLINFO_STRING + 18,
    CURLINFO_REDIRECT_TIME = CURLINFO_DOUBLE + 19,
    CURLINFO_REDIRECT_COUNT = CURLINFO_LONG + 20,
    CURLINFO_PRIVATE = CURLINFO_STRING + 21,
    CURLINFO_HTTP_CONNECTCODE = CURLINFO_LONG + 22,
    CURLINFO_HTTPAUTH_AVAIL = CURLINFO_LONG + 23,
    CURLINFO_PROXYAUTH_AVAIL = CURLINFO_LONG + 24,
    CURLINFO_OS_ERRNO = CURLINFO_LONG + 25,
    CURLINFO_NUM_CONNECTS = CURLINFO_LONG + 26,
    CURLINFO_SSL_ENGINES = CURLINFO_SLIST + 27,
    CURLINFO_COOKIELIST = CURLINFO_SLIST + 28,
    CURLINFO_LASTSOCKET = CURLINFO_LONG + 29,
    CURLINFO_FTP_ENTRY_PATH = CURLINFO_STRING + 30,
    CURLINFO_REDIRECT_URL = CURLINFO_STRING + 31,
    CURLINFO_PRIMARY_IP = CURLINFO_STRING + 32,
    CURLINFO_APPCONNECT_TIME = CURLINFO_DOUBLE + 33,
    CURLINFO_CERTINFO = CURLINFO_PTR + 34,
    CURLINFO_CONDITION_UNMET = CURLINFO_LONG + 35,
    CURLINFO_RTSP_SESSION_ID = CURLINFO_STRING + 36,
    CURLINFO_RTSP_CLIENT_CSEQ = CURLINFO_LONG + 37,
    CURLINFO_RTSP_SERVER_CSEQ = CURLINFO_LONG + 38,
    CURLINFO_RTSP_CSEQ_RECV = CURLINFO_LONG + 39,
    CURLINFO_PRIMARY_PORT = CURLINFO_LONG + 40,
    CURLINFO_LOCAL_IP = CURLINFO_STRING + 41,
    CURLINFO_LOCAL_PORT = CURLINFO_LONG + 42,
    CURLINFO_TLS_SESSION = CURLINFO_PTR + 43,
    CURLINFO_ACTIVESOCKET = CURLINFO_SOCKET + 44,
    CURLINFO_TLS_SSL_PTR = CURLINFO_PTR + 45,
    CURLINFO_HTTP_VERSION = CURLINFO_LONG + 46,
    CURLINFO_PROXY_SSL_VERIFYRESULT = CURLINFO_LONG + 47,
    CURLINFO_PROTOCOL = CURLINFO_LONG + 48,
    CURLINFO_SCHEME = CURLINFO_STRING + 49,
    CURLINFO_TOTAL_TIME_T = CURLINFO_OFF_T + 50,
    CURLINFO_NAMELOOKUP_TIME_T = CURLINFO_OFF_T + 51,
    CURLINFO_CONNECT_TIME_T = CURLINFO_OFF_T + 52,
    CURLINFO_PRETRANSFER_TIME_T = CURLINFO_OFF_T + 53,
    CURLINFO_STARTTRANSFER_TIME_T = CURLINFO_OFF_T + 54,
    CURLINFO_REDIRECT_TIME_T = CURLINFO_OFF_T + 55,
    CURLINFO_APPCONNECT_TIME_T = CURLINFO_OFF_T + 56,
    CURLINFO_RETRY_AFTER = CURLINFO_OFF_T + 57,
    CURLINFO_EFFECTIVE_METHOD = CURLINFO_STRING + 58,
    CURLINFO_PROXY_ERROR = CURLINFO_LONG + 59,
    CURLINFO_REFERER = CURLINFO_STRING + 60,
    CURLINFO_LASTONE = 60,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLoption {
    CURLOPT_WRITEDATA = CURLOPTTYPE_CBPOINT + 1,
    CURLOPT_URL = CURLOPTTYPE_STRINGPOINT + 2,
    CURLOPT_PORT = CURLOPTTYPE_LONG + 3,
    CURLOPT_PROXY = CURLOPTTYPE_STRINGPOINT + 4,
    CURLOPT_USERPWD = CURLOPTTYPE_STRINGPOINT + 5,
    CURLOPT_PROXYUSERPWD = CURLOPTTYPE_STRINGPOINT + 6,
    CURLOPT_RANGE = CURLOPTTYPE_STRINGPOINT + 7,
    CURLOPT_READDATA = CURLOPTTYPE_CBPOINT + 9,
    CURLOPT_ERRORBUFFER = CURLOPTTYPE_OBJECTPOINT + 10,
    CURLOPT_WRITEFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 11,
    CURLOPT_READFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 12,
    CURLOPT_TIMEOUT = CURLOPTTYPE_LONG + 13,
    CURLOPT_INFILESIZE = CURLOPTTYPE_LONG + 14,
    CURLOPT_POSTFIELDS = CURLOPTTYPE_OBJECTPOINT + 15,
    CURLOPT_REFERER = CURLOPTTYPE_STRINGPOINT + 16,
    CURLOPT_FTPPORT = CURLOPTTYPE_STRINGPOINT + 17,
    CURLOPT_USERAGENT = CURLOPTTYPE_STRINGPOINT + 18,
    CURLOPT_LOW_SPEED_LIMIT = CURLOPTTYPE_LONG + 19,
    CURLOPT_LOW_SPEED_TIME = CURLOPTTYPE_LONG + 20,
    CURLOPT_RESUME_FROM = CURLOPTTYPE_LONG + 21,
    CURLOPT_COOKIE = CURLOPTTYPE_STRINGPOINT + 22,
    CURLOPT_HTTPHEADER = CURLOPTTYPE_SLISTPOINT + 23,
    CURLOPT_HTTPPOST = CURLOPTTYPE_OBJECTPOINT + 24,
    CURLOPT_SSLCERT = CURLOPTTYPE_STRINGPOINT + 25,
    CURLOPT_KEYPASSWD = CURLOPTTYPE_STRINGPOINT + 26,
    CURLOPT_CRLF = CURLOPTTYPE_LONG + 27,
    CURLOPT_QUOTE = CURLOPTTYPE_SLISTPOINT + 28,
    CURLOPT_HEADERDATA = CURLOPTTYPE_CBPOINT + 29,
    CURLOPT_COOKIEFILE = CURLOPTTYPE_STRINGPOINT + 31,
    CURLOPT_SSLVERSION = CURLOPTTYPE_VALUES + 32,
    CURLOPT_TIMECONDITION = CURLOPTTYPE_VALUES + 33,
    CURLOPT_TIMEVALUE = CURLOPTTYPE_LONG + 34,
    CURLOPT_CUSTOMREQUEST = CURLOPTTYPE_STRINGPOINT + 36,
    CURLOPT_STDERR = CURLOPTTYPE_OBJECTPOINT + 37,
    CURLOPT_POSTQUOTE = CURLOPTTYPE_SLISTPOINT + 39,
    CURLOPT_OBSOLETE40 = CURLOPTTYPE_OBJECTPOINT + 40,
    CURLOPT_VERBOSE = CURLOPTTYPE_LONG + 41,
    CURLOPT_HEADER = CURLOPTTYPE_LONG + 42,
    CURLOPT_NOPROGRESS = CURLOPTTYPE_LONG + 43,
    CURLOPT_NOBODY = CURLOPTTYPE_LONG + 44,
    CURLOPT_FAILONERROR = CURLOPTTYPE_LONG + 45,
    CURLOPT_UPLOAD = CURLOPTTYPE_LONG + 46,
    CURLOPT_POST = CURLOPTTYPE_LONG + 47,
    CURLOPT_DIRLISTONLY = CURLOPTTYPE_LONG + 48,
    CURLOPT_APPEND = CURLOPTTYPE_LONG + 50,
    CURLOPT_NETRC = CURLOPTTYPE_VALUES + 51,
    CURLOPT_FOLLOWLOCATION = CURLOPTTYPE_LONG + 52,
    CURLOPT_TRANSFERTEXT = CURLOPTTYPE_LONG + 53,
    CURLOPT_PUT = CURLOPTTYPE_LONG + 54,
    CURLOPT_PROGRESSFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 56,
    CURLOPT_XFERINFODATA = CURLOPTTYPE_CBPOINT + 57,
    CURLOPT_AUTOREFERER = CURLOPTTYPE_LONG + 58,
    CURLOPT_PROXYPORT = CURLOPTTYPE_LONG + 59,
    CURLOPT_POSTFIELDSIZE = CURLOPTTYPE_LONG + 60,
    CURLOPT_HTTPPROXYTUNNEL = CURLOPTTYPE_LONG + 61,
    CURLOPT_INTERFACE = CURLOPTTYPE_STRINGPOINT + 62,
    CURLOPT_KRBLEVEL = CURLOPTTYPE_STRINGPOINT + 63,
    CURLOPT_SSL_VERIFYPEER = CURLOPTTYPE_LONG + 64,
    CURLOPT_CAINFO = CURLOPTTYPE_STRINGPOINT + 65,
    CURLOPT_MAXREDIRS = CURLOPTTYPE_LONG + 68,
    CURLOPT_FILETIME = CURLOPTTYPE_LONG + 69,
    CURLOPT_TELNETOPTIONS = CURLOPTTYPE_SLISTPOINT + 70,
    CURLOPT_MAXCONNECTS = CURLOPTTYPE_LONG + 71,
    CURLOPT_OBSOLETE72 = CURLOPTTYPE_LONG + 72,
    CURLOPT_FRESH_CONNECT = CURLOPTTYPE_LONG + 74,
    CURLOPT_FORBID_REUSE = CURLOPTTYPE_LONG + 75,
    CURLOPT_RANDOM_FILE = CURLOPTTYPE_STRINGPOINT + 76,
    CURLOPT_EGDSOCKET = CURLOPTTYPE_STRINGPOINT + 77,
    CURLOPT_CONNECTTIMEOUT = CURLOPTTYPE_LONG + 78,
    CURLOPT_HEADERFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 79,
    CURLOPT_HTTPGET = CURLOPTTYPE_LONG + 80,
    CURLOPT_SSL_VERIFYHOST = CURLOPTTYPE_LONG + 81,
    CURLOPT_COOKIEJAR = CURLOPTTYPE_STRINGPOINT + 82,
    CURLOPT_SSL_CIPHER_LIST = CURLOPTTYPE_STRINGPOINT + 83,
    CURLOPT_HTTP_VERSION = CURLOPTTYPE_VALUES + 84,
    CURLOPT_FTP_USE_EPSV = CURLOPTTYPE_LONG + 85,
    CURLOPT_SSLCERTTYPE = CURLOPTTYPE_STRINGPOINT + 86,
    CURLOPT_SSLKEY = CURLOPTTYPE_STRINGPOINT + 87,
    CURLOPT_SSLKEYTYPE = CURLOPTTYPE_STRINGPOINT + 88,
    CURLOPT_SSLENGINE = CURLOPTTYPE_STRINGPOINT + 89,
    CURLOPT_SSLENGINE_DEFAULT = CURLOPTTYPE_LONG + 90,
    CURLOPT_DNS_USE_GLOBAL_CACHE = CURLOPTTYPE_LONG + 91,
    CURLOPT_DNS_CACHE_TIMEOUT = CURLOPTTYPE_LONG + 92,
    CURLOPT_PREQUOTE = CURLOPTTYPE_SLISTPOINT + 93,
    CURLOPT_DEBUGFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 94,
    CURLOPT_DEBUGDATA = CURLOPTTYPE_CBPOINT + 95,
    CURLOPT_COOKIESESSION = CURLOPTTYPE_LONG + 96,
    CURLOPT_CAPATH = CURLOPTTYPE_STRINGPOINT + 97,
    CURLOPT_BUFFERSIZE = CURLOPTTYPE_LONG + 98,
    CURLOPT_NOSIGNAL = CURLOPTTYPE_LONG + 99,
    CURLOPT_SHARE = CURLOPTTYPE_OBJECTPOINT + 100,
    CURLOPT_PROXYTYPE = CURLOPTTYPE_VALUES + 101,
    CURLOPT_ACCEPT_ENCODING = CURLOPTTYPE_STRINGPOINT + 102,
    CURLOPT_PRIVATE = CURLOPTTYPE_OBJECTPOINT + 103,
    CURLOPT_HTTP200ALIASES = CURLOPTTYPE_SLISTPOINT + 104,
    CURLOPT_UNRESTRICTED_AUTH = CURLOPTTYPE_LONG + 105,
    CURLOPT_FTP_USE_EPRT = CURLOPTTYPE_LONG + 106,
    CURLOPT_HTTPAUTH = CURLOPTTYPE_VALUES + 107,
    CURLOPT_SSL_CTX_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 108,
    CURLOPT_SSL_CTX_DATA = CURLOPTTYPE_CBPOINT + 109,
    CURLOPT_FTP_CREATE_MISSING_DIRS = CURLOPTTYPE_LONG + 110,
    CURLOPT_PROXYAUTH = CURLOPTTYPE_VALUES + 111,
    CURLOPT_FTP_RESPONSE_TIMEOUT = CURLOPTTYPE_LONG + 112,
    CURLOPT_IPRESOLVE = CURLOPTTYPE_VALUES + 113,
    CURLOPT_MAXFILESIZE = CURLOPTTYPE_LONG + 114,
    CURLOPT_INFILESIZE_LARGE = CURLOPTTYPE_OFF_T + 115,
    CURLOPT_RESUME_FROM_LARGE = CURLOPTTYPE_OFF_T + 116,
    CURLOPT_MAXFILESIZE_LARGE = CURLOPTTYPE_OFF_T + 117,
    CURLOPT_NETRC_FILE = CURLOPTTYPE_STRINGPOINT + 118,
    CURLOPT_USE_SSL = CURLOPTTYPE_VALUES + 119,
    CURLOPT_POSTFIELDSIZE_LARGE = CURLOPTTYPE_OFF_T + 120,
    CURLOPT_TCP_NODELAY = CURLOPTTYPE_LONG + 121,
    CURLOPT_FTPSSLAUTH = CURLOPTTYPE_VALUES + 129,
    CURLOPT_IOCTLFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 130,
    CURLOPT_IOCTLDATA = CURLOPTTYPE_CBPOINT + 131,
    CURLOPT_FTP_ACCOUNT = CURLOPTTYPE_STRINGPOINT + 134,
    CURLOPT_COOKIELIST = CURLOPTTYPE_STRINGPOINT + 135,
    CURLOPT_IGNORE_CONTENT_LENGTH = CURLOPTTYPE_LONG + 136,
    CURLOPT_FTP_SKIP_PASV_IP = CURLOPTTYPE_LONG + 137,
    CURLOPT_FTP_FILEMETHOD = CURLOPTTYPE_VALUES + 138,
    CURLOPT_LOCALPORT = CURLOPTTYPE_LONG + 139,
    CURLOPT_LOCALPORTRANGE = CURLOPTTYPE_LONG + 140,
    CURLOPT_CONNECT_ONLY = CURLOPTTYPE_LONG + 141,
    CURLOPT_CONV_FROM_NETWORK_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 142,
    CURLOPT_CONV_TO_NETWORK_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 143,
    CURLOPT_CONV_FROM_UTF8_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 144,
    CURLOPT_MAX_SEND_SPEED_LARGE = CURLOPTTYPE_OFF_T + 145,
    CURLOPT_MAX_RECV_SPEED_LARGE = CURLOPTTYPE_OFF_T + 146,
    CURLOPT_FTP_ALTERNATIVE_TO_USER = CURLOPTTYPE_STRINGPOINT + 147,
    CURLOPT_SOCKOPTFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 148,
    CURLOPT_SOCKOPTDATA = CURLOPTTYPE_CBPOINT + 149,
    CURLOPT_SSL_SESSIONID_CACHE = CURLOPTTYPE_LONG + 150,
    CURLOPT_SSH_AUTH_TYPES = CURLOPTTYPE_VALUES + 151,
    CURLOPT_SSH_PUBLIC_KEYFILE = CURLOPTTYPE_STRINGPOINT + 152,
    CURLOPT_SSH_PRIVATE_KEYFILE = CURLOPTTYPE_STRINGPOINT + 153,
    CURLOPT_FTP_SSL_CCC = CURLOPTTYPE_LONG + 154,
    CURLOPT_TIMEOUT_MS = CURLOPTTYPE_LONG + 155,
    CURLOPT_CONNECTTIMEOUT_MS = CURLOPTTYPE_LONG + 156,
    CURLOPT_HTTP_TRANSFER_DECODING = CURLOPTTYPE_LONG + 157,
    CURLOPT_HTTP_CONTENT_DECODING = CURLOPTTYPE_LONG + 158,
    CURLOPT_NEW_FILE_PERMS = CURLOPTTYPE_LONG + 159,
    CURLOPT_NEW_DIRECTORY_PERMS = CURLOPTTYPE_LONG + 160,
    CURLOPT_POSTREDIR = CURLOPTTYPE_VALUES + 161,
    CURLOPT_SSH_HOST_PUBLIC_KEY_MD5 = CURLOPTTYPE_STRINGPOINT + 162,
    CURLOPT_OPENSOCKETFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 163,
    CURLOPT_OPENSOCKETDATA = CURLOPTTYPE_CBPOINT + 164,
    CURLOPT_COPYPOSTFIELDS = CURLOPTTYPE_OBJECTPOINT + 165,
    CURLOPT_PROXY_TRANSFER_MODE = CURLOPTTYPE_LONG + 166,
    CURLOPT_SEEKFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 167,
    CURLOPT_SEEKDATA = CURLOPTTYPE_CBPOINT + 168,
    CURLOPT_CRLFILE = CURLOPTTYPE_STRINGPOINT + 169,
    CURLOPT_ISSUERCERT = CURLOPTTYPE_STRINGPOINT + 170,
    CURLOPT_ADDRESS_SCOPE = CURLOPTTYPE_LONG + 171,
    CURLOPT_CERTINFO = CURLOPTTYPE_LONG + 172,
    CURLOPT_USERNAME = CURLOPTTYPE_STRINGPOINT + 173,
    CURLOPT_PASSWORD = CURLOPTTYPE_STRINGPOINT + 174,
    CURLOPT_PROXYUSERNAME = CURLOPTTYPE_STRINGPOINT + 175,
    CURLOPT_PROXYPASSWORD = CURLOPTTYPE_STRINGPOINT + 176,
    CURLOPT_NOPROXY = CURLOPTTYPE_STRINGPOINT + 177,
    CURLOPT_TFTP_BLKSIZE = CURLOPTTYPE_LONG + 178,
    CURLOPT_SOCKS5_GSSAPI_SERVICE = CURLOPTTYPE_STRINGPOINT + 179,
    CURLOPT_SOCKS5_GSSAPI_NEC = CURLOPTTYPE_LONG + 180,
    CURLOPT_PROTOCOLS = CURLOPTTYPE_LONG + 181,
    CURLOPT_REDIR_PROTOCOLS = CURLOPTTYPE_LONG + 182,
    CURLOPT_SSH_KNOWNHOSTS = CURLOPTTYPE_STRINGPOINT + 183,
    CURLOPT_SSH_KEYFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 184,
    CURLOPT_SSH_KEYDATA = CURLOPTTYPE_CBPOINT + 185,
    CURLOPT_MAIL_FROM = CURLOPTTYPE_STRINGPOINT + 186,
    CURLOPT_MAIL_RCPT = CURLOPTTYPE_SLISTPOINT + 187,
    CURLOPT_FTP_USE_PRET = CURLOPTTYPE_LONG + 188,
    CURLOPT_RTSP_REQUEST = CURLOPTTYPE_VALUES + 189,
    CURLOPT_RTSP_SESSION_ID = CURLOPTTYPE_STRINGPOINT + 190,
    CURLOPT_RTSP_STREAM_URI = CURLOPTTYPE_STRINGPOINT + 191,
    CURLOPT_RTSP_TRANSPORT = CURLOPTTYPE_STRINGPOINT + 192,
    CURLOPT_RTSP_CLIENT_CSEQ = CURLOPTTYPE_LONG + 193,
    CURLOPT_RTSP_SERVER_CSEQ = CURLOPTTYPE_LONG + 194,
    CURLOPT_INTERLEAVEDATA = CURLOPTTYPE_CBPOINT + 195,
    CURLOPT_INTERLEAVEFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 196,
    CURLOPT_WILDCARDMATCH = CURLOPTTYPE_LONG + 197,
    CURLOPT_CHUNK_BGN_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 198,
    CURLOPT_CHUNK_END_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 199,
    CURLOPT_FNMATCH_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 200,
    CURLOPT_CHUNK_DATA = CURLOPTTYPE_CBPOINT + 201,
    CURLOPT_FNMATCH_DATA = CURLOPTTYPE_CBPOINT + 202,
    CURLOPT_RESOLVE = CURLOPTTYPE_SLISTPOINT + 203,
    CURLOPT_TLSAUTH_USERNAME = CURLOPTTYPE_STRINGPOINT + 204,
    CURLOPT_TLSAUTH_PASSWORD = CURLOPTTYPE_STRINGPOINT + 205,
    CURLOPT_TLSAUTH_TYPE = CURLOPTTYPE_STRINGPOINT + 206,
    CURLOPT_TRANSFER_ENCODING = CURLOPTTYPE_LONG + 207,
    CURLOPT_CLOSESOCKETFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 208,
    CURLOPT_CLOSESOCKETDATA = CURLOPTTYPE_CBPOINT + 209,
    CURLOPT_GSSAPI_DELEGATION = CURLOPTTYPE_VALUES + 210,
    CURLOPT_DNS_SERVERS = CURLOPTTYPE_STRINGPOINT + 211,
    CURLOPT_ACCEPTTIMEOUT_MS = CURLOPTTYPE_LONG + 212,
    CURLOPT_TCP_KEEPALIVE = CURLOPTTYPE_LONG + 213,
    CURLOPT_TCP_KEEPIDLE = CURLOPTTYPE_LONG + 214,
    CURLOPT_TCP_KEEPINTVL = CURLOPTTYPE_LONG + 215,
    CURLOPT_SSL_OPTIONS = CURLOPTTYPE_VALUES + 216,
    CURLOPT_MAIL_AUTH = CURLOPTTYPE_STRINGPOINT + 217,
    CURLOPT_SASL_IR = CURLOPTTYPE_LONG + 218,
    CURLOPT_XFERINFOFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 219,
    CURLOPT_XOAUTH2_BEARER = CURLOPTTYPE_STRINGPOINT + 220,
    CURLOPT_DNS_INTERFACE = CURLOPTTYPE_STRINGPOINT + 221,
    CURLOPT_DNS_LOCAL_IP4 = CURLOPTTYPE_STRINGPOINT + 222,
    CURLOPT_DNS_LOCAL_IP6 = CURLOPTTYPE_STRINGPOINT + 223,
    CURLOPT_LOGIN_OPTIONS = CURLOPTTYPE_STRINGPOINT + 224,
    CURLOPT_SSL_ENABLE_NPN = CURLOPTTYPE_LONG + 225,
    CURLOPT_SSL_ENABLE_ALPN = CURLOPTTYPE_LONG + 226,
    CURLOPT_EXPECT_100_TIMEOUT_MS = CURLOPTTYPE_LONG + 227,
    CURLOPT_PROXYHEADER = CURLOPTTYPE_SLISTPOINT + 228,
    CURLOPT_HEADEROPT = CURLOPTTYPE_VALUES + 229,
    CURLOPT_PINNEDPUBLICKEY = CURLOPTTYPE_STRINGPOINT + 230,
    CURLOPT_UNIX_SOCKET_PATH = CURLOPTTYPE_STRINGPOINT + 231,
    CURLOPT_SSL_VERIFYSTATUS = CURLOPTTYPE_LONG + 232,
    CURLOPT_SSL_FALSESTART = CURLOPTTYPE_LONG + 233,
    CURLOPT_PATH_AS_IS = CURLOPTTYPE_LONG + 234,
    CURLOPT_PROXY_SERVICE_NAME = CURLOPTTYPE_STRINGPOINT + 235,
    CURLOPT_SERVICE_NAME = CURLOPTTYPE_STRINGPOINT + 236,
    CURLOPT_PIPEWAIT = CURLOPTTYPE_LONG + 237,
    CURLOPT_DEFAULT_PROTOCOL = CURLOPTTYPE_STRINGPOINT + 238,
    CURLOPT_STREAM_WEIGHT = CURLOPTTYPE_LONG + 239,
    CURLOPT_STREAM_DEPENDS = CURLOPTTYPE_OBJECTPOINT + 240,
    CURLOPT_STREAM_DEPENDS_E = CURLOPTTYPE_OBJECTPOINT + 241,
    CURLOPT_TFTP_NO_OPTIONS = CURLOPTTYPE_LONG + 242,
    CURLOPT_CONNECT_TO = CURLOPTTYPE_SLISTPOINT + 243,
    CURLOPT_TCP_FASTOPEN = CURLOPTTYPE_LONG + 244,
    CURLOPT_KEEP_SENDING_ON_ERROR = CURLOPTTYPE_LONG + 245,
    CURLOPT_PROXY_CAINFO = CURLOPTTYPE_STRINGPOINT + 246,
    CURLOPT_PROXY_CAPATH = CURLOPTTYPE_STRINGPOINT + 247,
    CURLOPT_PROXY_SSL_VERIFYPEER = CURLOPTTYPE_LONG + 248,
    CURLOPT_PROXY_SSL_VERIFYHOST = CURLOPTTYPE_LONG + 249,
    CURLOPT_PROXY_SSLVERSION = CURLOPTTYPE_VALUES + 250,
    CURLOPT_PROXY_TLSAUTH_USERNAME = CURLOPTTYPE_STRINGPOINT + 251,
    CURLOPT_PROXY_TLSAUTH_PASSWORD = CURLOPTTYPE_STRINGPOINT + 252,
    CURLOPT_PROXY_TLSAUTH_TYPE = CURLOPTTYPE_STRINGPOINT + 253,
    CURLOPT_PROXY_SSLCERT = CURLOPTTYPE_STRINGPOINT + 254,
    CURLOPT_PROXY_SSLCERTTYPE = CURLOPTTYPE_STRINGPOINT + 255,
    CURLOPT_PROXY_SSLKEY = CURLOPTTYPE_STRINGPOINT + 256,
    CURLOPT_PROXY_SSLKEYTYPE = CURLOPTTYPE_STRINGPOINT + 257,
    CURLOPT_PROXY_KEYPASSWD = CURLOPTTYPE_STRINGPOINT + 258,
    CURLOPT_PROXY_SSL_CIPHER_LIST = CURLOPTTYPE_STRINGPOINT + 259,
    CURLOPT_PROXY_CRLFILE = CURLOPTTYPE_STRINGPOINT + 260,
    CURLOPT_PROXY_SSL_OPTIONS = CURLOPTTYPE_LONG + 261,
    CURLOPT_PRE_PROXY = CURLOPTTYPE_STRINGPOINT + 262,
    CURLOPT_PROXY_PINNEDPUBLICKEY = CURLOPTTYPE_STRINGPOINT + 263,
    CURLOPT_ABSTRACT_UNIX_SOCKET = CURLOPTTYPE_STRINGPOINT + 264,
    CURLOPT_SUPPRESS_CONNECT_HEADERS = CURLOPTTYPE_LONG + 265,
    CURLOPT_REQUEST_TARGET = CURLOPTTYPE_STRINGPOINT + 266,
    CURLOPT_SOCKS5_AUTH = CURLOPTTYPE_LONG + 267,
    CURLOPT_SSH_COMPRESSION = CURLOPTTYPE_LONG + 268,
    CURLOPT_MIMEPOST = CURLOPTTYPE_OBJECTPOINT + 269,
    CURLOPT_TIMEVALUE_LARGE = CURLOPTTYPE_OFF_T + 270,
    CURLOPT_HAPPY_EYEBALLS_TIMEOUT_MS = CURLOPTTYPE_LONG + 271,
    CURLOPT_RESOLVER_START_FUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 272,
    CURLOPT_RESOLVER_START_DATA = CURLOPTTYPE_CBPOINT + 273,
    CURLOPT_HAPROXYPROTOCOL = CURLOPTTYPE_LONG + 274,
    CURLOPT_DNS_SHUFFLE_ADDRESSES = CURLOPTTYPE_LONG + 275,
    CURLOPT_TLS13_CIPHERS = CURLOPTTYPE_STRINGPOINT + 276,
    CURLOPT_PROXY_TLS13_CIPHERS = CURLOPTTYPE_STRINGPOINT + 277,
    CURLOPT_DISALLOW_USERNAME_IN_URL = CURLOPTTYPE_LONG + 278,
    CURLOPT_DOH_URL = CURLOPTTYPE_STRINGPOINT + 279,
    CURLOPT_UPLOAD_BUFFERSIZE = CURLOPTTYPE_LONG + 280,
    CURLOPT_UPKEEP_INTERVAL_MS = CURLOPTTYPE_LONG + 281,
    CURLOPT_CURLU = CURLOPTTYPE_OBJECTPOINT + 282,
    CURLOPT_TRAILERFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 283,
    CURLOPT_TRAILERDATA = CURLOPTTYPE_CBPOINT + 284,
    CURLOPT_HTTP09_ALLOWED = CURLOPTTYPE_LONG + 285,
    CURLOPT_ALTSVC_CTRL = CURLOPTTYPE_LONG + 286,
    CURLOPT_ALTSVC = CURLOPTTYPE_STRINGPOINT + 287,
    CURLOPT_MAXAGE_CONN = CURLOPTTYPE_LONG + 288,
    CURLOPT_SASL_AUTHZID = CURLOPTTYPE_STRINGPOINT + 289,
    CURLOPT_MAIL_RCPT_ALLLOWFAILS = CURLOPTTYPE_LONG + 290,
    CURLOPT_SSLCERT_BLOB = CURLOPTTYPE_BLOB + 291,
    CURLOPT_SSLKEY_BLOB = CURLOPTTYPE_BLOB + 292,
    CURLOPT_PROXY_SSLCERT_BLOB = CURLOPTTYPE_BLOB + 293,
    CURLOPT_PROXY_SSLKEY_BLOB = CURLOPTTYPE_BLOB + 294,
    CURLOPT_ISSUERCERT_BLOB = CURLOPTTYPE_BLOB + 295,
    CURLOPT_PROXY_ISSUERCERT = CURLOPTTYPE_STRINGPOINT + 296,
    CURLOPT_PROXY_ISSUERCERT_BLOB = CURLOPTTYPE_BLOB + 297,
    CURLOPT_SSL_EC_CURVES = CURLOPTTYPE_STRINGPOINT + 298,
    CURLOPT_HSTS_CTRL = CURLOPTTYPE_LONG + 299,
    CURLOPT_HSTS = CURLOPTTYPE_STRINGPOINT + 300,
    CURLOPT_HSTSREADFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 301,
    CURLOPT_HSTSREADDATA = CURLOPTTYPE_CBPOINT + 302,
    CURLOPT_HSTSWRITEFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 303,
    CURLOPT_HSTSWRITEDATA = CURLOPTTYPE_CBPOINT + 304,
    CURLOPT_AWS_SIGV4 = CURLOPTTYPE_STRINGPOINT + 305,
    CURLOPT_DOH_SSL_VERIFYPEER = CURLOPTTYPE_LONG + 306,
    CURLOPT_DOH_SSL_VERIFYHOST = CURLOPTTYPE_LONG + 307,
    CURLOPT_DOH_SSL_VERIFYSTATUS = CURLOPTTYPE_LONG + 308,
    CURLOPT_CAINFO_BLOB = CURLOPTTYPE_BLOB + 309,
    CURLOPT_PROXY_CAINFO_BLOB = CURLOPTTYPE_BLOB + 310,
    CURLOPT_SSH_HOST_PUBLIC_KEY_SHA256 = CURLOPTTYPE_STRINGPOINT + 311,
    CURLOPT_PREREQFUNCTION = CURLOPTTYPE_FUNCTIONPOINT + 312,
    CURLOPT_PREREQDATA = CURLOPTTYPE_CBPOINT + 313,
    CURLOPT_MAXLIFETIME_CONN = CURLOPTTYPE_LONG + 314,
    CURLOPT_MIME_OPTIONS = CURLOPTTYPE_LONG + 315,
    CURLOPT_LASTENTRY,
}

pub const CURLOPT_FILE: CURLoption = CURLoption::CURLOPT_WRITEDATA;
pub const CURLOPT_INFILE: CURLoption = CURLoption::CURLOPT_READDATA;
pub const CURLOPT_WRITEHEADER: CURLoption = CURLoption::CURLOPT_HEADERDATA;
pub const CURLOPT_WRITEINFO: CURLoption = CURLoption::CURLOPT_OBSOLETE40;
pub const CURLOPT_CLOSEPOLICY: CURLoption = CURLoption::CURLOPT_OBSOLETE72;
pub const CURLOPT_SSLKEYPASSWD: CURLoption = CURLoption::CURLOPT_KEYPASSWD;
pub const CURLOPT_FTPAPPEND: CURLoption = CURLoption::CURLOPT_APPEND;
pub const CURLOPT_FTPLISTONLY: CURLoption = CURLoption::CURLOPT_DIRLISTONLY;
pub const CURLOPT_FTP_SSL: CURLoption = CURLoption::CURLOPT_USE_SSL;
pub const CURLOPT_SSLCERTPASSWD: CURLoption = CURLoption::CURLOPT_KEYPASSWD;
pub const CURLOPT_KRB4LEVEL: CURLoption = CURLoption::CURLOPT_KRBLEVEL;
pub const CURLOPT_POST301: CURLoption = CURLoption::CURLOPT_POSTREDIR;

#[repr(C)]
pub struct curl_ssl_backend {
    pub id: curl_sslbackend,
    pub name: *const c_char,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CURLsslset {
    CURLSSLSET_OK = 0,
    CURLSSLSET_UNKNOWN_BACKEND,
    CURLSSLSET_TOO_LATE,
    CURLSSLSET_NO_BACKENDS,
}

extern \"C\" {
    pub fn curl_strequal(s1: *const c_char, s2: *const c_char) -> c_int;
    pub fn curl_strnequal(s1: *const c_char, s2: *const c_char, n: usize) -> c_int;
    pub fn curl_mime_init(easy: *mut CURL) -> *mut curl_mime;
    pub fn curl_mime_free(mime: *mut curl_mime);
    pub fn curl_mime_addpart(mime: *mut curl_mime) -> *mut curl_mimepart;
    pub fn curl_mime_name(part: *mut curl_mimepart, name: *const c_char) -> CURLcode;
    pub fn curl_mime_filename(part: *mut curl_mimepart, filename: *const c_char) -> CURLcode;
    pub fn curl_mime_type(part: *mut curl_mimepart, mimetype: *const c_char) -> CURLcode;
    pub fn curl_mime_encoder(part: *mut curl_mimepart, encoding: *const c_char) -> CURLcode;
    pub fn curl_mime_data(
        part: *mut curl_mimepart,
        data: *const c_char,
        datasize: usize,
    ) -> CURLcode;
    pub fn curl_mime_filedata(part: *mut curl_mimepart, filename: *const c_char) -> CURLcode;
    pub fn curl_mime_data_cb(
        part: *mut curl_mimepart,
        datasize: curl_off_t,
        readfunc: curl_read_callback,
        seekfunc: curl_seek_callback,
        freefunc: curl_free_callback,
        arg: *mut c_void,
    ) -> CURLcode;
    pub fn curl_mime_subparts(part: *mut curl_mimepart, subparts: *mut curl_mime) -> CURLcode;
    pub fn curl_mime_headers(
        part: *mut curl_mimepart,
        headers: *mut curl_slist,
        take_ownership: c_int,
    ) -> CURLcode;
    pub fn curl_formadd(
        httppost: *mut *mut curl_httppost,
        last_post: *mut *mut curl_httppost,
        ...
    ) -> CURLFORMcode;
    pub fn curl_formget(
        form: *mut curl_httppost,
        arg: *mut c_void,
        append: curl_formget_callback,
    ) -> c_int;
    pub fn curl_formfree(form: *mut curl_httppost);
    pub fn curl_getenv(variable: *const c_char) -> *mut c_char;
    pub fn curl_version() -> *mut c_char;
    pub fn curl_easy_escape(handle: *mut CURL, string: *const c_char, length: c_int)
        -> *mut c_char;
    pub fn curl_escape(string: *const c_char, length: c_int) -> *mut c_char;
    pub fn curl_easy_unescape(
        handle: *mut CURL,
        string: *const c_char,
        length: c_int,
        outlength: *mut c_int,
    ) -> *mut c_char;
    pub fn curl_unescape(string: *const c_char, length: c_int) -> *mut c_char;
    pub fn curl_free(p: *mut c_void);
    pub fn curl_global_init(flags: c_long) -> CURLcode;
    pub fn curl_global_init_mem(
        flags: c_long,
        m: curl_malloc_callback,
        f: curl_free_callback,
        r: curl_realloc_callback,
        s: curl_strdup_callback,
        c: curl_calloc_callback,
    ) -> CURLcode;
    pub fn curl_global_cleanup();
    pub fn curl_global_sslset(
        id: curl_sslbackend,
        name: *const c_char,
        avail: *mut *const *const curl_ssl_backend,
    ) -> CURLsslset;
    pub fn curl_slist_append(list: *mut curl_slist, data: *const c_char) -> *mut curl_slist;
    pub fn curl_slist_free_all(list: *mut curl_slist);
    pub fn curl_getdate(p: *const c_char, unused: *const libc::time_t) -> libc::time_t;
    pub fn curl_share_init() -> *mut CURLSH;
    pub fn curl_share_setopt(share: *mut CURLSH, option: CURLSHoption, ...) -> CURLSHcode;
    pub fn curl_share_cleanup(share: *mut CURLSH) -> CURLSHcode;
    pub fn curl_version_info(age: CURLversion) -> *mut curl_version_info_data;
    pub fn curl_easy_strerror(code: CURLcode) -> *const c_char;
    pub fn curl_share_strerror(code: CURLSHcode) -> *const c_char;
    pub fn curl_easy_pause(handle: *mut CURL, bitmask: c_int) -> CURLcode;
}

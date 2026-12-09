//! A small kernel/CRT HLE: enough to get the MSVC runtime through startup.
//!
//! Every function is defined with the Windows x64 ABI (`extern "win64"`), so
//! the title can call it with no trampoline.

use std::path::Path;
use std::sync::OnceLock;

use larp_pe::ImportSymbol;

static TEB: OnceLock<usize> = OnceLock::new();
static IMAGE_BASE: OnceLock<usize> = OnceLock::new();
static EXE_PATH: OnceLock<String> = OnceLock::new();
static EXE_WIDE: OnceLock<Vec<u16>> = OnceLock::new();
static CMDLINE_WIDE: OnceLock<Vec<u16>> = OnceLock::new();
static START: OnceLock<std::time::Instant> = OnceLock::new();

pub fn set_teb(p: usize) {
    let _ = TEB.set(p);
}
pub fn set_image_base(p: usize) {
    let _ = IMAGE_BASE.set(p);
}

/// Directory of the title executable (for relative file opens).
pub fn exe_dir() -> Option<std::path::PathBuf> {
    EXE_PATH
        .get()
        .and_then(|p| std::path::Path::new(p).parent().map(|d| d.to_path_buf()))
}

static IMAGES: OnceLock<std::sync::Mutex<Vec<(usize, usize)>>> = OnceLock::new();

/// Record a mapped module's [base, base+size) for RtlPcToFileHeader.
pub fn register_image(base: usize, size: usize) {
    let list = IMAGES.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    list.lock().unwrap_or_else(|e| e.into_inner()).push((base, size));
}
pub fn set_exe_path(p: &Path) {    let _ = START.set(std::time::Instant::now());
    let s = p.to_string_lossy().into_owned();
    let _ = EXE_PATH.set(s.clone());
    let _ = EXE_WIDE.set(wide(&s));
    let cmd = format!("\"{s}\"");
    let _ = CMDLINE_WIDE.set(wide(&cmd));
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "C" {
    fn __stdio_common_vsprintf();
    fn __stdio_common_vsprintf_s();
    fn __stdio_common_vsnprintf_s();
    fn __stdio_common_vswprintf();
    fn __stdio_common_vswprintf_s();
    fn __stdio_common_vfprintf();
    fn __stdio_common_vfwprintf();
}

pub fn symbol(dll: &str, sym: &ImportSymbol) -> Option<usize> {
    let name = match sym {
        ImportSymbol::Name { name, .. } => name.as_str(),
        ImportSymbol::Ordinal(o) => return ordinal_symbol(dll, *o),
    };
    if let Some(f) = crate::files::symbol(name) {
        return Some(f);
    }
    let f: usize = match name {
        "GetSystemTimeAsFileTime" => get_system_time_as_filetime as *const () as usize,
        "GetSystemTimePreciseAsFileTime" => get_system_time_as_filetime as *const () as usize,
        "GetSystemTime" => get_system_time as *const () as usize,
        "GetLocalTime" => get_local_time as *const () as usize,
        "GetTickCount" => get_tick_count as *const () as usize,
        "GetTickCount64" => get_tick_count64 as *const () as usize,
        "QueryPerformanceCounter" => query_performance_counter as *const () as usize,
        "QueryPerformanceFrequency" => query_performance_frequency as *const () as usize,
        "GetCurrentProcess" => get_current_process as *const () as usize,
        "GetCurrentProcessId" => get_current_process_id as *const () as usize,
        "GetCurrentThreadId" => get_current_thread_id as *const () as usize,
        "GetCurrentThread" => get_current_thread as *const () as usize,
        "GetStartupInfoW" => get_startup_info_w as *const () as usize,
        "GetStartupInfoA" => get_startup_info_a as *const () as usize,
        "GetModuleHandleW" => get_module_handle_w as *const () as usize,
        "GetModuleHandleA" => get_module_handle_a as *const () as usize,
        "GetModuleFileNameW" => get_module_file_name_w as *const () as usize,
        "GetModuleFileNameA" => get_module_file_name_a as *const () as usize,
        "GetCommandLineW" => get_command_line_w as *const () as usize,
        "GetCommandLineA" => get_command_line_a as *const () as usize,
        "GetProcAddress" => get_proc_address as *const () as usize,
        "LoadLibraryW" | "LoadLibraryExW" => load_library_w as *const () as usize,
        "LoadLibraryA" | "LoadLibraryExA" => load_library_a as *const () as usize,
        "FreeLibrary" => free_library as *const () as usize,
        "GetLastError" => get_last_error as *const () as usize,
        "SetLastError" => set_last_error as *const () as usize,
        "SetUnhandledExceptionFilter" => set_unhandled_exception_filter as *const () as usize,
        "UnhandledExceptionFilter" => unhandled_exception_filter as *const () as usize,
        "EncodePointer" | "DecodePointer" => encode_pointer as *const () as usize,
        "AcquireSRWLockExclusive" => acquire_srw_exclusive as *const () as usize,
        "ReleaseSRWLockExclusive" => release_srw as *const () as usize,
        "AcquireSRWLockShared" => acquire_srw_exclusive as *const () as usize,
        "ReleaseSRWLockShared" => release_srw as *const () as usize,
        "InitializeSRWLock" => initialize_srw as *const () as usize,
        "InitializeCriticalSection" => initialize_cs as *const () as usize,
        "InitializeCriticalSectionAndSpinCount" => initialize_cs_spin as *const () as usize,
        "InitializeCriticalSectionEx" => initialize_cs_spin as *const () as usize,
        "FlsAlloc" => fls_alloc as *const () as usize,
        "FlsFree" => fls_free as *const () as usize,
        "FlsGetValue" => fls_get as *const () as usize,
        "FlsSetValue" => fls_set as *const () as usize,
        "EnterCriticalSection" => enter_cs as *const () as usize,
        "LeaveCriticalSection" => leave_cs as *const () as usize,
        "DeleteCriticalSection" => delete_cs as *const () as usize,
        "Sleep" => sleep as *const () as usize,
        "SwitchToThread" => switch_to_thread as *const () as usize,
        "GetProcessHeap" => get_process_heap as *const () as usize,
        "HeapAlloc" => heap_alloc as *const () as usize,
        "HeapFree" => heap_free as *const () as usize,
        "HeapReAlloc" => heap_realloc as *const () as usize,
        "HeapSize" => heap_size as *const () as usize,
        "LocalFree" => local_free as *const () as usize,
        "GetVersion" => get_version as *const () as usize,
        "IsProcessorFeaturePresent" => is_processor_feature_present as *const () as usize,
        "GlobalMemoryStatusEx" => global_memory_status_ex as *const () as usize,
        "GetSystemInfo" => get_system_info as *const () as usize,
        "GetNativeSystemInfo" => get_system_info as *const () as usize,
        "GetLogicalProcessorInformation" => get_logical_processor_information as *const () as usize,
        "sinf" => sinf_fn as *const () as usize,
        "cosf" => cosf_fn as *const () as usize,
        "tanf" => tanf_fn as *const () as usize,
        "asinf" => asinf_fn as *const () as usize,
        "acosf" => acosf_fn as *const () as usize,
        "atanf" => atanf_fn as *const () as usize,
        "atan2f" => atan2f_fn as *const () as usize,
        "sqrtf" => sqrtf_fn as *const () as usize,
        "powf" => powf_fn as *const () as usize,
        "expf" => expf_fn as *const () as usize,
        "logf" => logf_fn as *const () as usize,
        "log2f" => log2f_fn as *const () as usize,
        "log10f" => log10f_fn as *const () as usize,
        "fabsf" => fabsf_fn as *const () as usize,
        "floorf" => floorf_fn as *const () as usize,
        "ceilf" => ceilf_fn as *const () as usize,
        "roundf" => roundf_fn as *const () as usize,
        "truncf" => truncf_fn as *const () as usize,
        "fmodf" => fmodf_fn as *const () as usize,
        "hypotf" => hypotf_fn as *const () as usize,
        "sin" => sin_fn as *const () as usize,
        "cos" => cos_fn as *const () as usize,
        "tan" => tan_fn as *const () as usize,
        "atan2" => atan2_fn as *const () as usize,
        "sqrt" => sqrt_fn as *const () as usize,
        "pow" => pow_fn as *const () as usize,
        "exp" => exp_fn as *const () as usize,
        "log" => log_fn as *const () as usize,
        "fabs" => fabs_fn as *const () as usize,
        "floor" => floor_fn as *const () as usize,
        "ceil" => ceil_fn as *const () as usize,
        "fmod" => fmod_fn as *const () as usize,
        "exp2f" => exp2f_fn as *const () as usize,
        "exp2" => exp2_fn as *const () as usize,
        "log1pf" => log1pf_fn as *const () as usize,
        "expm1f" => expm1f_fn as *const () as usize,
        "copysignf" => copysignf_fn as *const () as usize,
        "copysign" => copysign_fn as *const () as usize,
        "ldexpf" => ldexpf_fn as *const () as usize,
        "frexpf" => frexpf_fn as *const () as usize,
        "modff" => modff_fn as *const () as usize,
        "nearbyintf" => nearbyintf_fn as *const () as usize,
        "rintf" => rintf_fn as *const () as usize,
        "fmaxf" => fmaxf_fn as *const () as usize,
        "fminf" => fminf_fn as *const () as usize,
        "cbrtf" => cbrtf_fn as *const () as usize,
        "sinhf" => sinhf_fn as *const () as usize,
        "coshf" => coshf_fn as *const () as usize,
        "tanhf" => tanhf_fn as *const () as usize,
        "_time64" => time64_fn as *const () as usize,
        "time" => time_fn as *const () as usize,
        "_difftime64" => difftime64_fn as *const () as usize,
        "_gmtime64" => gmtime64_fn as *const () as usize,
        "_gmtime64_s" => gmtime64_s_fn as *const () as usize,
        "_localtime64_s" => localtime64_s_fn as *const () as usize,
        "_mktime64" => mktime64_fn as *const () as usize,
        "_mkgmtime64" => mkgmtime64_fn as *const () as usize,
        "_ftime64" => ftime64_fn as *const () as usize,
        "strftime" => strftime_fn as *const () as usize,
        "rand_s" => rand_s_fn as *const () as usize,
        "qsort" => qsort_fn as *const () as usize,
        "bsearch" => bsearch_fn as *const () as usize,
        // UCRT startup
        "_initialize_onexit_table" => init_onexit_table as *const () as usize,
        "_register_onexit_function" => register_onexit as *const () as usize,
        "_crt_atexit" => crt_atexit as *const () as usize,
        "_execute_onexit_table" => execute_onexit as *const () as usize,
        "_initialize_narrow_environment" => init_narrow_env as *const () as usize,
        "_configure_narrow_argv" => configure_narrow_argv as *const () as usize,
        "_set_app_type" => set_app_type as *const () as usize,
        "_initterm" => initterm as *const () as usize,
        "_initterm_e" => initterm_e as *const () as usize,
        "_get_narrow_winmain_command_line" => get_narrow_cmdline as *const () as usize,
        "__p___argc" => p_argc as *const () as usize,
        "__p___argv" => p_argv as *const () as usize,
        "_get_errno" => get_errno as *const () as usize,
        "_set_errno" => set_errno as *const () as usize,
        "_errno" => errno_ptr as *const () as usize,
        "_set_invalid_parameter_handler" => set_invalid_handler as *const () as usize,
        "_invalid_parameter_noinfo" => invalid_noinfo as *const () as usize,
        "_invalid_parameter_noinfo_noreturn" => invalid_noinfo as *const () as usize,
        "_seh_filter_exe" => seh_filter_exe as *const () as usize,
        "_register_thread_local_exe_atexit_callback" => reg_tls_atexit as *const () as usize,
        "_exit" | "exit" => c_exit_code as *const () as usize,
        "_c_exit" => c_exit_fast as *const () as usize,
        "_cexit" => c_exit as *const () as usize,
        "abort" | "terminate" => abort_fn as *const () as usize,
        "malloc" => ucrt_malloc as *const () as usize,
        "calloc" => ucrt_calloc as *const () as usize,
        "realloc" => ucrt_realloc as *const () as usize,
        "free" => ucrt_free as *const () as usize,
        "_set_new_mode" => set_new_mode as *const () as usize,
        "_configthreadlocale" => config_thread_locale as *const () as usize,
        "localeconv" => localeconv_fn as *const () as usize,
        "rand" => rand_fn as *const () as usize,
        "srand" => srand_fn as *const () as usize,
        "InitializeSListHead" => slist_init as *const () as usize,
        "InterlockedPushEntrySList" => slist_push as *const () as usize,
        "InterlockedPopEntrySList" => slist_pop as *const () as usize,
        "InterlockedFlushSList" => slist_flush as *const () as usize,
        "QueryDepthSList" => slist_depth as *const () as usize,
        "__acrt_iob_func" => acrt_iob_func as *const () as usize,
        "__stdio_common_vsprintf" => __stdio_common_vsprintf as usize,
        "__stdio_common_vsprintf_s" => __stdio_common_vsprintf_s as usize,
        "__stdio_common_vsnprintf_s" => __stdio_common_vsnprintf_s as usize,
        "__stdio_common_vswprintf" => __stdio_common_vswprintf as usize,
        "__stdio_common_vswprintf_s" => __stdio_common_vswprintf_s as usize,
        "__stdio_common_vfprintf" => __stdio_common_vfprintf as usize,
        "__stdio_common_vfwprintf" => __stdio_common_vfwprintf as usize,
        "fwrite" => fwrite as *const () as usize,
        "_lock_locales" => lock_locales as *const () as usize,
        "_unlock_locales" => lock_locales as *const () as usize,
        "setlocale" => setlocale_fn as *const () as usize,
        "_wsetlocale" => wsetlocale_fn as *const () as usize,
        "_create_locale" => create_locale_fn as *const () as usize,
        "_free_locale" => free_locale_fn as *const () as usize,
        "_get_current_locale" => get_current_locale_fn as *const () as usize,
        "_get_stream_buffer_pointers" => get_stream_buffer_pointers as *const () as usize,
        "_isatty" => isatty as *const () as usize,
        "___lc_codepage_func" => lc_codepage as *const () as usize,
        "___lc_collate_cp_func" => lc_codepage as *const () as usize,
        "___lc_handle_func" => lc_handle as *const () as usize,
        "___lc_locale_name_func" => lc_locale_name as *const () as usize,
        "_getmbcp" => lc_codepage as *const () as usize,
        "_setmbcp" => set_mbcp as *const () as usize,
        "__pctype_func" => pctype_func as *const () as usize,
        "___mb_cur_max_func" => mb_cur_max as *const () as usize,
        "___mb_cur_max_l_func" => mb_cur_max as *const () as usize,
        "MultiByteToWideChar" => mb2wc as *const () as usize,
        "WideCharToMultiByte" => wc2mb as *const () as usize,
        "RtlPcToFileHeader" => rtl_pc_to_file_header as *const () as usize,
        "DisableThreadLibraryCalls" => disable_thread_library_calls as *const () as usize,
        "_set_fmode" => set_fmode as *const () as usize,
        "_get_fmode" => get_fmode as *const () as usize,
        "_get_initial_narrow_environment" => initial_narrow_env as *const () as usize,
        "_get_initial_wide_environment" => initial_wide_env as *const () as usize,
        "_controlfp_s" => controlfp_s as *const () as usize,
        "_clearfp" => float_status as *const () as usize,
        "_statusfp" => float_status as *const () as usize,
        "_fpreset" => fpreset as *const () as usize,
        "__p__commode" => p_commode as *const () as usize,
        "__p__fmode" => p_fmode as *const () as usize,
        "RegOpenKeyW" => reg_open_key as *const () as usize,
        "RegOpenKeyExW" => reg_open_key_ex as *const () as usize,
        "RegCloseKey" => reg_close_key as *const () as usize,
        "RegQueryValueExW" => reg_query_value as *const () as usize,
        "RegQueryValueExA" => reg_query_value as *const () as usize,
        "RegGetValueW" => reg_get_value as *const () as usize,
        "RegCreateKeyExW" => reg_create_key as *const () as usize,
        "RegSetValueExW" => reg_set_value as *const () as usize,
        "RegEnumKeyExW" => reg_enum_empty as *const () as usize,
        "RegEnumValueW" => reg_enum_empty as *const () as usize,
        "RegDeleteKeyW" => reg_ok as *const () as usize,
        "RegDeleteValueW" => reg_ok as *const () as usize,
        "RegQueryInfoKeyW" => reg_query_info as *const () as usize,
        "RegisterAppStateChangeNotification" => register_app_state as *const () as usize,
        "UnregisterAppStateChangeNotification" => unregister_app_state as *const () as usize,
        "GetCurrentAppState" => get_current_app_state as *const () as usize,
        "RegisterAppConstrainedChangeNotification" => register_app_constrained as *const () as usize,
        "UnregisterAppConstrainedChangeNotification" => unregister_app_state as *const () as usize,
        "WSAStartup" => wsa_startup as *const () as usize,        "WSACleanup" => wsa_cleanup as *const () as usize,
        "WSAGetLastError" => wsa_get_last_error as *const () as usize,
        "WSASetLastError" => wsa_set_last_error as *const () as usize,
        "D3D12ConfigureVirtualMemoryX" => d3d12_configure_vm as *const () as usize,
        "XMemAlloc" => xmem_alloc as *const () as usize,
        "XMemAllocDefault" => xmem_alloc as *const () as usize,
        "XMemFree" => xmem_free as *const () as usize,
        "XMemFreeDefault" => xmem_free as *const () as usize,
        "XMemVirtualAlloc" => xmem_virtual_alloc as *const () as usize,
        "XMemGetWorkingSetStatistics" => xmem_zero as *const () as usize,
        "XMemIsToolsMemAvailable" => xmem_false as *const () as usize,
        "XMemAllocatePhysicalPages" => xmem_zero as *const () as usize,
        "XMemFreePhysicalPages" => xmem_zero as *const () as usize,
        "XMemMapPhysicalPages" => xmem_false as *const () as usize,
        "XMemMapPhysicalPagesScatter" => xmem_false as *const () as usize,
        "XMemTransferMemory" => xmem_false as *const () as usize,
        "CreateEventW" => create_event_w as *const () as usize,
        "CreateEventA" => create_event_a as *const () as usize,
        "CreateSemaphoreExW" => create_semaphore as *const () as usize,
        "CreateSemaphoreW" => create_semaphore_w as *const () as usize,
        "CreateMutexW" => create_mutex_w as *const () as usize,
        "CreateMutexA" => create_mutex_a as *const () as usize,
        "WaitForSingleObject" => wait_single as *const () as usize,
        "WaitForSingleObjectEx" => wait_single_ex as *const () as usize,
        "SetEvent" => set_event as *const () as usize,
        "ResetEvent" => reset_event as *const () as usize,
        "ReleaseSemaphore" => release_semaphore as *const () as usize,
        "ReleaseMutex" => release_mutex as *const () as usize,
        "CreateThread" => create_thread as *const () as usize,
        "CloseHandle" => close_handle as *const () as usize,
        "GetExitCodeThread" => get_exit_code_thread as *const () as usize,
        "GetThreadId" => get_thread_id as *const () as usize,
        "SetThreadPriority" => thread_priority_ok as *const () as usize,
        "GetThreadPriority" => thread_priority_get as *const () as usize,
        "ResumeThread" => resume_thread as *const () as usize,
        "SuspendThread" => resume_thread as *const () as usize,
        "OpenThread" => open_thread as *const () as usize,
        "GetThreadGroupAffinity" => get_thread_group_affinity as *const () as usize,
        "SetThreadGroupAffinity" => thread_priority_ok as *const () as usize,
        "GetActiveProcessorGroupCount" => one as *const () as usize,
        "GetActiveProcessorCount" => active_processor_count as *const () as usize,
        "GetCurrentProcessorNumber" => zero as *const () as usize,
        "SetThreadIdealProcessor" => zero as *const () as usize,
        "SetProcessPriorityBoost" => one as *const () as usize,
        "SetThreadPriorityBoost" => one as *const () as usize,
        "GetProcessPriorityBoost" => get_boost as *const () as usize,
        "GetThreadPriorityBoost" => get_boost as *const () as usize,
        "GetUserDefaultGeoName" => get_user_geo as *const () as usize,
        "GetUserDefaultLocaleName" => get_user_locale_name as *const () as usize,
        "strlen" => strlen_fn as *const () as usize,
        "wcslen" => wcslen_fn as *const () as usize,
        "strcmp" => strcmp_fn as *const () as usize,
        "wcscmp" => wcscmp_fn as *const () as usize,
        "_stricmp" => stricmp_fn as *const () as usize,
        "_wcsicmp" => wcsicmp_fn as *const () as usize,
        "strncmp" => strncmp_fn as *const () as usize,
        "wcsncmp" => wcsncmp_fn as *const () as usize,
        "strcpy" => strcpy_fn as *const () as usize,
        "wcscpy" => wcscpy_fn as *const () as usize,
        "strncpy" => strncpy_fn as *const () as usize,
        "wcsncpy" => wcsncpy_fn as *const () as usize,
        "strcat" => strcat_fn as *const () as usize,
        "wcscat" => wcscat_fn as *const () as usize,
        "memcpy" => memcpy_fn as *const () as usize,
        "memmove" => memmove_fn as *const () as usize,
        "memset" => memset_fn as *const () as usize,
        "memcmp" => memcmp_fn as *const () as usize,
        "memchr" => memchr_fn as *const () as usize,
        "strchr" => strchr_fn as *const () as usize,
        "strrchr" => strrchr_fn as *const () as usize,
        "wcschr" => wcschr_fn as *const () as usize,
        "wcsrchr" => wcsrchr_fn as *const () as usize,
        "strstr" => strstr_fn as *const () as usize,
        "wcsstr" => wcsstr_fn as *const () as usize,
        "_wcsdup" => wcsdup_fn as *const () as usize,
        "_strdup" => strdup_fn as *const () as usize,
        "_strnicmp" => strnicmp_fn as *const () as usize,
        "_wcsnicmp" => wcsnicmp_fn as *const () as usize,
        "DStorageGetFactory" => crate::dstorage::get_factory as usize,
        "strtok_s" => strtok_s_fn as *const () as usize,
        "strnlen" => strnlen_fn as *const () as usize,
        "strspn" => strspn_fn as *const () as usize,
        "strcspn" => strcspn_fn as *const () as usize,
        "strpbrk" => strpbrk_fn as *const () as usize,
        "fputs" => fputs as *const () as usize,
        "fputc" => fputc as *const () as usize,
        "fflush" => fflush as *const () as usize,
        "fclose" => fclose as *const () as usize,
        "_fileno" => fileno as *const () as usize,
        "_setmode" => setmode as *const () as usize,
        "setvbuf" => setvbuf as *const () as usize,
        "puts" => puts as *const () as usize,
        "putchar" => putchar as *const () as usize,
        _ => return None,
    };
    Some(f)
}

#[repr(C)]
pub struct FileTime {
    pub low: u32,
    pub high: u32,
}

#[repr(C)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub milliseconds: u16,
}

fn ft_100ns() -> u64 {
    const EPOCH: u64 = 116_444_736_000_000_000;
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    ns / 100 + EPOCH
}

unsafe extern "win64" fn get_system_time_as_filetime(out: *mut FileTime) {
    if !out.is_null() {
        let v = ft_100ns();
        unsafe {
            (*out).low = v as u32;
            (*out).high = (v >> 32) as u32;
        }
    }
}

unsafe extern "win64" fn get_system_time(out: *mut SystemTime) {
    fill_system_time(out, false);
}
unsafe extern "win64" fn get_local_time(out: *mut SystemTime) {
    fill_system_time(out, true);
}

fn fill_system_time(out: *mut SystemTime, local: bool) {
    if out.is_null() {
        return;
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let rc = unsafe {
        if local {
            libc::localtime_r(&secs, &mut tm)
        } else {
            libc::gmtime_r(&secs, &mut tm)
        }
    };
    if rc.is_null() {
        return;
    }
    unsafe {
        (*out).year = (tm.tm_year + 1900) as u16;
        (*out).month = (tm.tm_mon + 1) as u16;
        (*out).day_of_week = tm.tm_wday as u16;
        (*out).day = tm.tm_mday as u16;
        (*out).hour = tm.tm_hour as u16;
        (*out).minute = tm.tm_min as u16;
        (*out).second = tm.tm_sec as u16;
        (*out).milliseconds = 0;
    }
}

fn uptime_ms() -> u64 {
    START
        .get()
        .map(|s| s.elapsed().as_millis() as u64)
        .unwrap_or(0)
}

extern "win64" fn get_tick_count() -> u32 {
    uptime_ms() as u32
}
extern "win64" fn get_tick_count64() -> u64 {
    uptime_ms()
}

unsafe extern "win64" fn query_performance_counter(out: *mut i64) -> i32 {
    if !out.is_null() {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: valid timespec.
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
        let v = ts.tv_sec as i64 * 1_000_000_000 + ts.tv_nsec as i64;
        unsafe { *out = v };
    }
    1
}

unsafe extern "win64" fn query_performance_frequency(out: *mut i64) -> i32 {
    if !out.is_null() {
        unsafe { *out = 1_000_000_000 };
    }
    1
}

extern "win64" fn get_current_process() -> usize {
    usize::MAX
}
extern "win64" fn get_current_thread() -> usize {
    usize::MAX - 1
}
extern "win64" fn get_current_process_id() -> u32 {
    std::process::id()
}
extern "win64" fn get_current_thread_id() -> u32 {
    // SAFETY: gettid has no preconditions.
    unsafe { libc::syscall(libc::SYS_gettid) as u32 }
}

unsafe extern "win64" fn get_startup_info_w(out: *mut u8) {
    if !out.is_null() {
        // SAFETY: STARTUPINFO is 104 bytes on x64.
        unsafe {
            std::ptr::write_bytes(out, 0, 104);
            std::ptr::write_unaligned(out as *mut u32, 104);
        }
    }
}
unsafe extern "win64" fn get_startup_info_a(out: *mut u8) {
    if !out.is_null() {
        // SAFETY: STARTUPINFOA is 68 bytes on x64.
        unsafe {
            std::ptr::write_bytes(out, 0, 68);
            std::ptr::write_unaligned(out as *mut u32, 68);
        }
    }
}

const FAKE_HMODULE: usize = 1;

fn known_module(n: &str) -> bool {
    let l = n.to_ascii_lowercase();
    l == "kernel32.dll"
        || l == "kernelbase.dll"
        || l == "ntdll.dll"
        || l == "ucrtbase.dll"
        || l == "user32.dll"
        || l == "advapi32.dll"
        || l == "vcruntime140.dll"
        || l == "vcruntime140_1.dll"
        || l == "msvcp140.dll"
        || l == "xgameruntime.dll"
        || l == "xmem.dll"
        || l == "d3d12_xs.dll"
        || l == "xg_xs.dll"
        || l == "xapu.dll"
        || l == "acphal.dll"
        || l == "gameinput.dll"
        || l == "xcurl.dll"
        || l == "bink2scarlett.dll"
        || l == "xboxbvhbuilder.dll"
        || l == "libhttpclient.gdk.dll"
        || l == "amd_fidelityfx_loader_xbox.dll"
        || l == "amd_fidelityfx_upscaler_xbox.dll"
        || l.starts_with("api-ms-win-")
        || l.starts_with("ext-ms-win-")
}

unsafe fn read_cstr(p: *const u8) -> String {
    let mut v = Vec::new();
    let mut i = 0;
    // SAFETY: caller passes a NUL-terminated string.
    while unsafe { *p.add(i) } != 0 && i < 4096 {
        v.push(unsafe { *p.add(i) });
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

unsafe fn read_wstr(p: *const u16) -> String {
    let mut v = Vec::new();
    let mut i = 0;
    // SAFETY: caller passes a NUL-terminated wide string.
    while unsafe { *p.add(i) } != 0 && i < 4096 {
        v.push(unsafe { *p.add(i) });
        i += 1;
    }
    String::from_utf16_lossy(&v)
}

extern "win64" fn generic_zero() -> usize {
    0
}

unsafe extern "win64" fn get_module_handle_w(name: *const u16) -> usize {
    if name.is_null() || unsafe { *name } == 0 {
        return IMAGE_BASE.get().copied().unwrap_or(0);
    }
    let n = unsafe { read_wstr(name) };
    if known_module(&n) {
        FAKE_HMODULE
    } else {
        0
    }
}

unsafe extern "win64" fn get_module_handle_a(name: *const u8) -> usize {
    if name.is_null() || unsafe { *name } == 0 {
        return IMAGE_BASE.get().copied().unwrap_or(0);
    }
    let n = unsafe { read_cstr(name) };
    if known_module(&n) {
        FAKE_HMODULE
    } else {
        0
    }
}

unsafe extern "win64" fn get_proc_address(_h: usize, name: *const u8) -> usize {
    if name.is_null() {
        return generic_zero as *const () as usize;
    }
    let n = unsafe { read_cstr(name) };
    let sym = ImportSymbol::Name {
        hint: 0,
        name: n.clone(),
    };
    if let Some(a) = symbol("", &sym) {
        return a;
    }
    if let Some(a) = crate::gdk::symbol(&n) {
        return a;
    }
    generic_zero as *const () as usize
}

unsafe extern "win64" fn load_library_w(name: *const u16) -> usize {
    if name.is_null() {
        return 0;
    }
    let n = unsafe { read_wstr(name) };
    if known_module(&n) {
        FAKE_HMODULE
    } else {
        0
    }
}

unsafe extern "win64" fn load_library_a(name: *const u8) -> usize {
    if name.is_null() {
        return 0;
    }
    let n = unsafe { read_cstr(name) };
    if known_module(&n) {
        FAKE_HMODULE
    } else {
        0
    }
}

extern "win64" fn free_library(_h: usize) -> i32 {
    1
}

unsafe extern "win64" fn get_module_file_name_w(_h: usize, buf: *mut u16, size: u32) -> u32 {
    let Some(w) = EXE_WIDE.get() else {
        return 0;
    };
    if buf.is_null() || size == 0 {
        return 0;
    }
    let n = (w.len().saturating_sub(1)).min(size as usize - 1);
    // SAFETY: caller provided a buffer of at least `size` u16s.
    unsafe {
        std::ptr::copy_nonoverlapping(w.as_ptr(), buf, n);
        *buf.add(n) = 0;
    }
    n as u32
}

unsafe extern "win64" fn get_module_file_name_a(_h: usize, buf: *mut u8, size: u32) -> u32 {
    let Some(p) = EXE_PATH.get() else {
        return 0;
    };
    if buf.is_null() || size == 0 {
        return 0;
    }
    let bytes = p.as_bytes();
    let n = bytes.len().min(size as usize - 1);
    // SAFETY: caller provided a buffer of at least `size` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, n);
        *buf.add(n) = 0;
    }
    n as u32
}

extern "win64" fn get_command_line_w() -> *const u16 {
    CMDLINE_WIDE
        .get()
        .map(|v| v.as_ptr())
        .unwrap_or(std::ptr::null())
}
extern "win64" fn get_command_line_a() -> *const u8 {
    b"\0".as_ptr()
}

extern "win64" fn disable_thread_library_calls(_h: usize) -> i32 {
    1
}

static mut FMODE: i32 = 0;

extern "win64" fn set_fmode(mode: i32) -> i32 {
    // SAFETY: our own global.
    unsafe { FMODE = mode };
    0
}
unsafe extern "win64" fn get_fmode(out: *mut i32) -> i32 {
    if !out.is_null() {
        // SAFETY: caller-provided out pointer.
        unsafe { *out = FMODE };
    }
    0
}

extern "win64" fn initial_narrow_env() -> *const u8 {
    b"\0".as_ptr()
}
static WIDE_EMPTY: [u16; 1] = [0];
extern "win64" fn initial_wide_env() -> *const u16 {
    WIDE_EMPTY.as_ptr()
}

unsafe extern "win64" fn controlfp_s(out: *mut u32, _new: u32, _mask: u32) -> i32 {
    if !out.is_null() {
        // SAFETY: caller-provided out pointer; default x87/SSE control word.
        unsafe { *out = 0x0008_001f };
    }
    0
}
extern "win64" fn float_status() -> u32 {
    0
}
extern "win64" fn fpreset() {}

static mut COMMODE: i32 = 0;
extern "win64" fn p_commode() -> *mut i32 {
    // SAFETY: address of our own static.
    unsafe { &raw mut COMMODE }
}
extern "win64" fn p_fmode() -> *mut i32 {
    // SAFETY: address of our own static.
    unsafe { &raw mut FMODE }
}

// --- registry: a virtual store whose reads say "not found". ---

const FAKE_HKEY: usize = 0x8000_0001;
const ERROR_SUCCESS: i32 = 0;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_NO_MORE_ITEMS: i32 = 259;

unsafe extern "win64" fn reg_open_key(_h: usize, _sub: *const u16, out: *mut usize) -> i32 {
    if !out.is_null() {
        unsafe { *out = FAKE_HKEY };
    }
    ERROR_SUCCESS
}
unsafe extern "win64" fn reg_open_key_ex(
    _h: usize,
    _sub: *const u16,
    _opts: u32,
    _sam: u32,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe { *out = FAKE_HKEY };
    }
    ERROR_SUCCESS
}
unsafe extern "win64" fn reg_create_key(
    _h: usize,
    _sub: *const u16,
    _res: u32,
    _class: *const u16,
    _opts: u32,
    _sam: u32,
    _sa: *mut u8,
    out: *mut usize,
    _disp: *mut u32,
) -> i32 {
    if !out.is_null() {
        unsafe { *out = FAKE_HKEY };
    }
    ERROR_SUCCESS
}
extern "win64" fn reg_close_key(_h: usize) -> i32 {
    ERROR_SUCCESS
}
unsafe extern "win64" fn reg_query_value(
    _h: usize,
    _name: *const u16,
    _res: *mut u32,
    ty: *mut u32,
    _data: *mut u8,
    cb: *mut u32,
) -> i32 {
    if !ty.is_null() {
        unsafe { *ty = 0 };
    }
    if !cb.is_null() {
        unsafe { *cb = 0 };
    }
    ERROR_FILE_NOT_FOUND
}
unsafe extern "win64" fn reg_get_value(
    _h: usize,
    _sub: *const u16,
    _name: *const u16,
    _flags: u32,
    _ty: *mut u32,
    _data: *mut u8,
    _cb: *mut u32,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}
unsafe extern "win64" fn reg_set_value(
    _h: usize,
    _name: *const u16,
    _res: u32,
    _ty: u32,
    _data: *const u8,
    _cb: u32,
) -> i32 {
    ERROR_SUCCESS
}
unsafe extern "win64" fn reg_enum_empty(
    _h: usize,
    _idx: u32,
    _name: *mut u16,
    _nlen: *mut u32,
    _res: *mut u32,
    _class: *mut u16,
    _clen: *mut u32,
    _ft: *mut u64,
) -> i32 {
    ERROR_NO_MORE_ITEMS
}
extern "win64" fn reg_ok() -> i32 {
    ERROR_SUCCESS
}
unsafe extern "win64" fn reg_query_info(
    _h: usize,
    _subkeys: *mut u32,
    _maxsub: *mut u32,
    _maxclass: *mut u32,
    _values: *mut u32,
    _maxname: *mut u32,
    _maxdata: *mut u32,
    _sa: *mut u32,
    _salen: *mut u32,
    _ft: *mut u64,
) -> i32 {
    ERROR_SUCCESS
}

extern "win64" fn get_last_error() -> u32 {
    let teb = TEB.get().copied().unwrap_or(0);
    if teb == 0 {
        return 0;
    }
    // SAFETY: TEB+0x68 is LastErrorValue.
    unsafe { std::ptr::read_unaligned((teb + 0x68) as *const u32) }
}
extern "win64" fn set_last_error(v: u32) {
    let teb = TEB.get().copied().unwrap_or(0);
    if teb != 0 {
        // SAFETY: TEB+0x68 is LastErrorValue.
        unsafe { std::ptr::write_unaligned((teb + 0x68) as *mut u32, v) };
    }
}

extern "win64" fn set_unhandled_exception_filter(_f: usize) -> usize {
    0
}
unsafe extern "win64" fn unhandled_exception_filter(_p: *mut u8) -> i32 {
    1
}

extern "win64" fn encode_pointer(p: usize) -> usize {
    p
}

const LOCK_FREE: usize = 0;
const LOCK_HELD: usize = 1;

unsafe fn lock(lockp: *mut usize) {
    let a = lockp as *mut std::sync::atomic::AtomicUsize;
    loop {
        // SAFETY: caller passed a pointer to a usize used as the lock word.
        if unsafe {
            (*a).compare_exchange(
                LOCK_FREE,
                LOCK_HELD,
                std::sync::atomic::Ordering::Acquire,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_ok()
        } {
            return;
        }
        std::hint::spin_loop();
    }
}

unsafe fn unlock(lockp: *mut usize) {
    let a = lockp as *mut std::sync::atomic::AtomicUsize;
    // SAFETY: caller holds the lock.
    unsafe { (*a).store(LOCK_FREE, std::sync::atomic::Ordering::Release) };
}

unsafe extern "win64" fn acquire_srw_exclusive(lockp: *mut usize) {
    unsafe { lock(lockp) };
}
unsafe extern "win64" fn release_srw(lockp: *mut usize) {
    unsafe { unlock(lockp) };
}
unsafe extern "win64" fn initialize_srw(lockp: *mut usize) {
    if !lockp.is_null() {
        unsafe { *lockp = LOCK_FREE };
    }
}

unsafe extern "win64" fn initialize_cs(cs: *mut u8) {
    if !cs.is_null() {
        // SAFETY: CRITICAL_SECTION is 40 bytes on x64.
        unsafe { std::ptr::write_bytes(cs, 0, 40) };
    }
}
unsafe extern "win64" fn initialize_cs_spin(cs: *mut u8, _spin: u32) -> i32 {
    unsafe { initialize_cs(cs) };
    1
}
unsafe extern "win64" fn enter_cs(cs: *mut u8) {
    if !cs.is_null() {
        unsafe { lock(cs as *mut usize) };
    }
}
unsafe extern "win64" fn leave_cs(cs: *mut u8) {
    if !cs.is_null() {
        unsafe { unlock(cs as *mut usize) };
    }
}
unsafe extern "win64" fn delete_cs(cs: *mut u8) {
    if !cs.is_null() {
        unsafe { std::ptr::write_bytes(cs, 0, 40) };
    }
}

extern "win64" fn sleep(ms: u32) {
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}
extern "win64" fn switch_to_thread() -> i32 {
    // SAFETY: sched_yield has no preconditions.
    unsafe { libc::sched_yield() };
    1
}

extern "win64" fn get_process_heap() -> usize {
    1
}

unsafe extern "win64" fn heap_alloc(_h: usize, flags: u32, bytes: usize) -> *mut u8 {
    // SAFETY: malloc.
    let p = unsafe { libc::malloc(bytes.max(1)) } as *mut u8;
    if !p.is_null() && flags & 0x8 != 0 {
        // SAFETY: allocation of `bytes`.
        unsafe { std::ptr::write_bytes(p, 0, bytes.max(1)) };
    }
    p
}
unsafe extern "win64" fn heap_free(_h: usize, _flags: u32, p: *mut u8) -> i32 {
    if !p.is_null() {
        // SAFETY: pointer from malloc/heap_alloc.
        unsafe { libc::free(p as *mut libc::c_void) };
    }
    1
}
unsafe extern "win64" fn heap_realloc(_h: usize, _flags: u32, p: *mut u8, bytes: usize) -> *mut u8 {
    // SAFETY: realloc of a malloc pointer.
    unsafe { libc::realloc(p as *mut libc::c_void, bytes.max(1)) as *mut u8 }
}
unsafe extern "win64" fn heap_size(_h: usize, _flags: u32, p: *mut u8) -> usize {
    if p.is_null() {
        0
    } else {
        // SAFETY: glibc usable size.
        unsafe { libc::malloc_usable_size(p as *mut libc::c_void) }
    }
}
unsafe extern "win64" fn local_free(p: *mut u8) -> *mut u8 {
    if !p.is_null() {
        // SAFETY: LocalAlloc memory is shown as malloc here.
        unsafe { libc::free(p as *mut libc::c_void) };
    }
    std::ptr::null_mut()
}

extern "win64" fn get_version() -> u32 {
    (10 << 24) | (0 << 16) | 19045
}
extern "win64" fn is_processor_feature_present(_feature: u32) -> i32 {
    1
}

#[repr(C)]
pub struct MemoryStatusEx {
    pub length: u32,
    pub memory_load: u32,
    pub total_phys: u64,
    pub avail_phys: u64,
    pub total_page_file: u64,
    pub avail_page_file: u64,
    pub total_virtual: u64,
    pub avail_virtual: u64,
    pub avail_extended_virtual: u64,
}

unsafe extern "win64" fn global_memory_status_ex(p: *mut MemoryStatusEx) -> i32 {
    if p.is_null() {
        return 0;
    }
    // SAFETY: caller provides a MEMORYSTATUSEX.
    unsafe {
        (*p).length = std::mem::size_of::<MemoryStatusEx>() as u32;
        (*p).memory_load = 40;
        (*p).total_phys = 64 << 30;
        (*p).avail_phys = 32 << 30;
        (*p).total_page_file = 64 << 30;
        (*p).avail_page_file = 32 << 30;
        (*p).total_virtual = 128 << 30;
        (*p).avail_virtual = 128 << 30;
        (*p).avail_extended_virtual = 0;
    }
    1
}

unsafe extern "win64" fn get_system_info(p: *mut u8) {
    if p.is_null() {
        return;
    }
    let nproc = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1) as u32;
    // SAFETY: SYSTEM_INFO is 48 bytes on x64.
    unsafe {
        std::ptr::write_bytes(p, 0, 48);
        std::ptr::write_unaligned(p.add(8) as *mut u32, 4096);
        std::ptr::write_unaligned(p.add(36) as *mut u32, nproc);
        std::ptr::write_unaligned(p.add(40) as *mut u32, 8664);
        std::ptr::write_unaligned(p.add(44) as *mut u32, 65536);
        std::ptr::write_unaligned(p.add(48) as *mut u16, 6);
        std::ptr::write_unaligned(p.add(50) as *mut u16, 0);
    }
}

#[allow(dead_code)]
fn _noop() {
    let _ = EXE_PATH.get();
}

// --- FLS (fiber-local storage), used by the MSVC thread-local destructors. ---

static FLS_NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

thread_local! {
    static FLS_VALUES: std::cell::RefCell<std::collections::HashMap<u32, usize>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

extern "win64" fn fls_alloc(_callback: usize) -> u32 {
    FLS_NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
extern "win64" fn fls_free(index: u32) -> i32 {
    FLS_VALUES.with(|m| {
        m.borrow_mut().remove(&index);
    });
    1
}
extern "win64" fn fls_get(index: u32) -> usize {
    FLS_VALUES.with(|m| m.borrow().get(&index).copied().unwrap_or(0))
}
extern "win64" fn fls_set(index: u32, value: usize) -> usize {
    FLS_VALUES.with(|m| m.borrow_mut().insert(index, value).unwrap_or(0))
}

// --- UCRT startup ---

fn atexit_list() -> &'static std::sync::Mutex<Vec<usize>> {
    static A: OnceLock<std::sync::Mutex<Vec<usize>>> = OnceLock::new();
    A.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

fn run_atexit() {
    let funcs: Vec<usize> = {
        let mut l = atexit_list().lock().unwrap_or_else(|e| e.into_inner());
        l.drain(..).rev().collect()
    };
    for f in funcs {
        if f != 0 {
            // SAFETY: addresses registered through the UCRT onexit APIs.
            let cb: extern "win64" fn() = unsafe { std::mem::transmute(f) };
            cb();
        }
    }
}

unsafe extern "win64" fn init_onexit_table(table: *mut u8) -> i32 {
    if !table.is_null() {
        // SAFETY: _onexit_table_t is three pointers.
        unsafe { std::ptr::write_bytes(table, 0, 24) };
    }
    0
}

unsafe extern "win64" fn register_onexit(_table: *mut u8, func: usize) -> i32 {
    if func != 0 {
        atexit_list()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(func);
    }
    0
}

unsafe extern "win64" fn execute_onexit(_table: *mut u8) -> i32 {
    run_atexit();
    0
}

extern "win64" fn crt_atexit(func: usize) -> i32 {
    if func != 0 {
        atexit_list()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(func);
    }
    0
}

extern "win64" fn init_narrow_env() -> i32 {
    0
}
extern "win64" fn configure_narrow_argv(_mode: i32) -> i32 {
    0
}
extern "win64" fn set_app_type(_app: u32) {}
extern "win64" fn reg_tls_atexit(_cb: usize) -> i32 {
    0
}

unsafe extern "win64" fn initterm(begin: *const usize, end: *const usize) {
    let mut p = begin;
    // SAFETY: caller passes a [begin, end) array of function pointers.
    unsafe {
        while p < end {
            let f = *p;
            if f != 0 {
                eprintln!("initterm: call {f:#x}");
                let cb: extern "win64" fn() = std::mem::transmute(f);
                cb();
                eprintln!("initterm: ret  {f:#x}");
            }
            p = p.add(1);
        }
    }
}

unsafe extern "win64" fn initterm_e(begin: *const usize, end: *const usize) -> i32 {
    let mut p = begin;
    // SAFETY: as above; stops at the first non-zero return.
    unsafe {
        while p < end {
            let f = *p;
            if f != 0 {
                eprintln!("initterm_e: call {f:#x}");
                let cb: extern "win64" fn() -> i32 = std::mem::transmute(f);
                let rc = cb();
                eprintln!("initterm_e: ret  {f:#x} -> {rc}");
                if rc != 0 {
                    return rc;
                }
            }
            p = p.add(1);
        }
    }
    0
}

extern "win64" fn get_narrow_cmdline() -> *mut u8 {
    b"\0".as_ptr() as *mut u8
}

static mut ARGC: i32 = 1;
static mut ARGV_STORAGE: [*mut u8; 2] = [std::ptr::null_mut(); 2];
static mut ARGV: *mut *mut u8 = std::ptr::null_mut();

extern "win64" fn p_argc() -> *mut i32 {
    // SAFETY: address of a static, never mutated.
    unsafe { &raw mut ARGC }
}
extern "win64" fn p_argv() -> *mut *mut *mut u8 {
    // SAFETY: initialise the static argv once, without forming a reference.
    unsafe {
        ARGV = std::ptr::addr_of_mut!(ARGV_STORAGE) as *mut *mut u8;
        &raw mut ARGV
    }
}

thread_local! {
    static ERRNO: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

extern "win64" fn errno_ptr() -> *mut i32 {
    ERRNO.with(|e| e.as_ptr())
}
unsafe extern "win64" fn get_errno(out: *mut i32) -> i32 {
    if !out.is_null() {
        unsafe { *out = ERRNO.with(|e| e.get()) };
    }
    0
}
extern "win64" fn set_errno(v: i32) -> i32 {
    ERRNO.with(|e| e.set(v));
    0
}

extern "win64" fn set_invalid_handler(_f: usize) -> usize {
    0
}
extern "win64" fn invalid_noinfo() {
    std::process::exit(3);
}
unsafe extern "win64" fn seh_filter_exe(_code: u32, _info: *mut u8) -> i32 {
    1
}

extern "win64" fn c_exit_code(code: i32) {
    run_atexit();
    std::process::exit(code);
}
extern "win64" fn c_exit_fast() {
    std::process::exit(0);
}
extern "win64" fn c_exit() {
    run_atexit();
}
extern "win64" fn abort_fn() {
    // SAFETY: abort has no preconditions.
    unsafe { libc::abort() };
}

unsafe extern "win64" fn ucrt_malloc(size: usize) -> *mut u8 {
    // SAFETY: malloc.
    unsafe { libc::malloc(size.max(1)) as *mut u8 }
}
unsafe extern "win64" fn ucrt_calloc(n: usize, size: usize) -> *mut u8 {
    // SAFETY: calloc.
    unsafe { libc::calloc(n.max(1), size.max(1)) as *mut u8 }
}
unsafe extern "win64" fn ucrt_realloc(p: *mut u8, size: usize) -> *mut u8 {
    // SAFETY: realloc of a malloc pointer.
    unsafe { libc::realloc(p as *mut libc::c_void, size.max(1)) as *mut u8 }
}
unsafe extern "win64" fn ucrt_free(p: *mut u8) {
    if !p.is_null() {
        // SAFETY: pointer from malloc/calloc/realloc.
        unsafe { libc::free(p as *mut libc::c_void) };
    }
}

extern "win64" fn set_new_mode(_m: i32) -> i32 {
    0
}
extern "win64" fn config_thread_locale(_m: i32) -> i32 {
    0
}

static mut LOCALE_CONV: [u8; 256] = [0; 256];
extern "win64" fn localeconv_fn() -> *mut u8 {
    // SAFETY: zeroed static lconv; fields read as empty strings/zeros.
    unsafe { std::ptr::addr_of_mut!(LOCALE_CONV) as *mut u8 }
}

static RAND_STATE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
extern "win64" fn rand_fn() -> i32 {
    let s = RAND_STATE.load(std::sync::atomic::Ordering::Relaxed);
    let s = s.wrapping_mul(1103515245).wrapping_add(12345);
    RAND_STATE.store(s, std::sync::atomic::Ordering::Relaxed);
    ((s >> 16) & 0x7fff) as i32
}
extern "win64" fn srand_fn(seed: u32) {
    RAND_STATE.store(seed | 1, std::sync::atomic::Ordering::Relaxed);
}

// --- SLIST: singly-linked lists. Single-threaded here, so a plain stack with
//     pointer at head[0] and depth at head[8] (16-byte header). ---

unsafe extern "win64" fn slist_init(head: *mut u8) {
    if !head.is_null() {
        // SAFETY: SLIST_HEADER is 16 bytes.
        unsafe { std::ptr::write_bytes(head, 0, 16) };
    }
}

unsafe extern "win64" fn slist_push(head: *mut u8, entry: *mut u8) -> *mut u8 {
    if head.is_null() || entry.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: head is a 16-byte header; entry's first word is its Next.
    unsafe {
        let old = std::ptr::read_unaligned(head as *const u64);
        std::ptr::write_unaligned(entry as *mut u64, old);
        std::ptr::write_unaligned(head as *mut u64, entry as u64);
        let depth = std::ptr::read_unaligned(head.add(8) as *const u64);
        std::ptr::write_unaligned(head.add(8) as *mut u64, depth.wrapping_add(1));
        old as *mut u8
    }
}

unsafe extern "win64" fn slist_pop(head: *mut u8) -> *mut u8 {
    if head.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: as above.
    unsafe {
        let old = std::ptr::read_unaligned(head as *const u64);
        if old != 0 {
            let next = std::ptr::read_unaligned(old as *const u64);
            std::ptr::write_unaligned(head as *mut u64, next);
            let depth = std::ptr::read_unaligned(head.add(8) as *const u64);
            std::ptr::write_unaligned(head.add(8) as *mut u64, depth.saturating_sub(1));
        }
        old as *mut u8
    }
}

unsafe extern "win64" fn slist_flush(head: *mut u8) -> *mut u8 {
    if head.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: as above.
    unsafe {
        let old = std::ptr::read_unaligned(head as *const u64);
        std::ptr::write_unaligned(head as *mut u64, 0);
        std::ptr::write_unaligned(head.add(8) as *mut u64, 0);
        old as *mut u8
    }
}

unsafe extern "win64" fn slist_depth(head: *mut u8) -> u16 {
    if head.is_null() {
        return 0;
    }
    // SAFETY: as above.
    unsafe { std::ptr::read_unaligned(head.add(8) as *const u64) as u16 }
}

// --- stdio: one 64-byte record per stream, fd at offset 0. ---

const FILE_REC: usize = 1024;
static mut FILES: [[u8; FILE_REC]; 3] = [[0; FILE_REC]; 3];

unsafe fn file_fd(file: *mut u8) -> i32 {
    if file.is_null() {
        return 1;
    }
    // SAFETY: our own 64-byte records.
    unsafe { std::ptr::read_unaligned(file as *const i32) }
}

unsafe fn write_all(fd: i32, data: &[u8]) -> usize {
    let mut done = 0;
    // SAFETY: plain write(2).
    unsafe {
        while done < data.len() {
            let n = libc::write(
                fd,
                data.as_ptr().add(done) as *const libc::c_void,
                data.len() - done,
            );
            if n <= 0 {
                break;
            }
            done += n as usize;
        }
    }
    done
}

extern "win64" fn acrt_iob_func(index: u32) -> *mut u8 {
    if index > 2 {
        return std::ptr::null_mut();
    }
    // SAFETY: our own table; set the fd each call (idempotent).
    unsafe {
        let p = (std::ptr::addr_of_mut!(FILES) as *mut u8).add(index as usize * FILE_REC);
        std::ptr::write_unaligned(p as *mut i32, index as i32);
        p
    }
}

unsafe extern "win64" fn fwrite(ptr: *const u8, size: usize, count: usize, file: *mut u8) -> usize {
    let total = size.saturating_mul(count);
    if total == 0 || ptr.is_null() {
        return 0;
    }
    let data = unsafe { std::slice::from_raw_parts(ptr, total) };
    let fd = unsafe { file_fd(file) };
    let written = unsafe { write_all(fd, data) };
    if size == 0 {
        0
    } else {
        written / size
    }
}

unsafe extern "win64" fn fputs(s: *const u8, file: *mut u8) -> i32 {
    if s.is_null() {
        return -1;
    }
    let mut n = 0;
    // SAFETY: NUL-terminated string.
    while unsafe { *s.add(n) } != 0 {
        n += 1;
    }
    let data = unsafe { std::slice::from_raw_parts(s, n) };
    let fd = unsafe { file_fd(file) };
    unsafe { write_all(fd, data) };
    0
}

unsafe extern "win64" fn fputc(c: i32, file: *mut u8) -> i32 {
    let byte = [c as u8];
    let fd = unsafe { file_fd(file) };
    unsafe { write_all(fd, &byte) };
    c
}

unsafe extern "win64" fn fflush(_file: *mut u8) -> i32 {
    0
}
unsafe extern "win64" fn fclose(_file: *mut u8) -> i32 {
    0
}
unsafe extern "win64" fn fileno(file: *mut u8) -> i32 {
    unsafe { file_fd(file) }
}
extern "win64" fn setmode(_fd: i32, _mode: i32) -> i32 {
    0
}
unsafe extern "win64" fn setvbuf(_file: *mut u8, _buf: *mut u8, _mode: i32, _size: usize) -> i32 {
    0
}

unsafe extern "win64" fn puts(s: *const u8) -> i32 {
    if s.is_null() {
        return -1;
    }
    let mut n = 0;
    // SAFETY: NUL-terminated string.
    while unsafe { *s.add(n) } != 0 {
        n += 1;
    }
    let data = unsafe { std::slice::from_raw_parts(s, n) };
    unsafe {
        write_all(1, data);
        write_all(1, b"\n");
    }
    0
}

unsafe extern "win64" fn putchar(c: i32) -> i32 {
    let byte = [c as u8];
    unsafe { write_all(1, &byte) };
    c
}

// --- locale ---

extern "win64" fn lock_locales() {}
extern "win64" fn free_locale_fn(_p: *mut u8) {}

static mut LOCALE_OBJ: [u8; 512] = [0; 512];

unsafe extern "win64" fn setlocale_fn(_category: i32, _locale: *const u8) -> *mut u8 {
    b"C\0".as_ptr() as *mut u8
}
static WIDE_C: [u16; 2] = [b'C' as u16, 0];

unsafe extern "win64" fn wsetlocale_fn(_category: i32, _locale: *const u16) -> *mut u16 {
    WIDE_C.as_ptr() as *mut u16
}
unsafe extern "win64" fn create_locale_fn(_category: i32, _locale: *const u8) -> *mut u8 {
    // SAFETY: our own zeroed locale object.
    unsafe { std::ptr::addr_of_mut!(LOCALE_OBJ) as *mut u8 }
}
unsafe extern "win64" fn get_current_locale_fn() -> *mut u8 {
    // SAFETY: our own zeroed locale object.
    unsafe { std::ptr::addr_of_mut!(LOCALE_OBJ) as *mut u8 }
}

unsafe extern "win64" fn get_stream_buffer_pointers(
    _file: *mut u8,
    base: *mut *mut u8,
    ptr: *mut *mut u8,
    count: *mut *mut i32,
) -> i32 {
    // SAFETY: caller-provided out pointers.
    unsafe {
        if !base.is_null() {
            *base = std::ptr::null_mut();
        }
        if !ptr.is_null() {
            *ptr = std::ptr::null_mut();
        }
        if !count.is_null() {
            *count = std::ptr::null_mut();
        }
    }
    0
}

extern "win64" fn isatty(fd: i32) -> i32 {
    if fd <= 2 {
        1
    } else {
        0
    }
}

extern "win64" fn lc_codepage() -> u32 {
    1252
}

static LCIDS: [u32; 8] = [0x0409; 8];
extern "win64" fn lc_handle() -> *const u32 {
    LCIDS.as_ptr()
}

static mut LOCALE_NAMES: [*const u16; 8] = [std::ptr::null(); 8];
static LOCALE_NAMES_INIT: std::sync::Once = std::sync::Once::new();

extern "win64" fn lc_locale_name() -> *const *const u16 {
    LOCALE_NAMES_INIT.call_once(|| {
        // SAFETY: initialise our own array once.
        unsafe {
            let p = std::ptr::addr_of_mut!(LOCALE_NAMES) as *mut *const u16;
            for i in 0..8 {
                std::ptr::write_unaligned(p.add(i), WIDE_C.as_ptr());
            }
        }
    });
    // SAFETY: initialised above and lives for the process.
    unsafe { std::ptr::addr_of!(LOCALE_NAMES) as *const *const u16 }
}
extern "win64" fn set_mbcp(_cp: i32) -> i32 {
    0
}

extern "win64" fn mb_cur_max() -> i32 {
    1
}

unsafe extern "win64" fn rtl_pc_to_file_header(pc: usize, out: *mut usize) -> usize {
    let mut found = 0usize;
    if let Some(list) = IMAGES.get() {
        if let Ok(l) = list.lock() {
            for &(base, size) in l.iter() {
                if pc >= base && pc < base + size {
                    found = base;
                    break;
                }
            }
        }
    }
    if !out.is_null() {
        // SAFETY: caller-provided out pointer.
        unsafe { *out = found };
    }
    found
}

const CP_UTF8: u32 = 65001;

unsafe extern "win64" fn mb2wc(
    cp: u32,
    _flags: u32,
    s: *const u8,
    cb: i32,
    out: *mut u16,
    cch: i32,
) -> i32 {
    if s.is_null() {
        return 0;
    }
    let n = if cb < 0 {
        // SAFETY: NUL-terminated input.
        unsafe { libc::strlen(s as *const libc::c_char) + 1 }
    } else {
        cb as usize
    };
    // SAFETY: caller supplied `n` bytes.
    let bytes = unsafe { std::slice::from_raw_parts(s, n) };
    let units: Vec<u16> = if cp == CP_UTF8 {
        String::from_utf8_lossy(bytes).encode_utf16().collect()
    } else {
        bytes.iter().map(|&b| b as u16).collect()
    };
    if cch == 0 {
        return units.len() as i32;
    }
    let m = units.len().min(cch.max(0) as usize);
    if !out.is_null() {
        // SAFETY: caller provides `cch` wide chars.
        unsafe { std::ptr::copy_nonoverlapping(units.as_ptr(), out, m) };
    }
    m as i32
}

unsafe extern "win64" fn wc2mb(
    cp: u32,
    _flags: u32,
    s: *const u16,
    cch: i32,
    out: *mut u8,
    cb: i32,
    _default: *const u8,
    _used: *mut i32,
) -> i32 {
    if s.is_null() {
        return 0;
    }
    let n = if cch < 0 {
        unsafe { wcslen_fn(s) + 1 }
    } else {
        cch as usize
    };
    // SAFETY: caller supplied `n` wide chars.
    let units = unsafe { std::slice::from_raw_parts(s, n) };
    let bytes: Vec<u8> = if cp == CP_UTF8 {
        String::from_utf16_lossy(units).into_bytes()
    } else {
        units.iter().map(|&u| u as u8).collect()
    };
    if cb == 0 {
        return bytes.len() as i32;
    }
    let m = bytes.len().min(cb.max(0) as usize);
    if !out.is_null() {
        // SAFETY: caller provides `cb` bytes.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, m) };
    }
    m as i32
}

// MSVC ctype flags.
const CT_UPPER: u16 = 0x0001;
const CT_LOWER: u16 = 0x0002;
const CT_DIGIT: u16 = 0x0004;
const CT_SPACE: u16 = 0x0008;
const CT_PUNCT: u16 = 0x0010;
const CT_CONTROL: u16 = 0x0020;
const CT_BLANK: u16 = 0x0040;
const CT_HEX: u16 = 0x0080;

static mut CTYPE: [u16; 256] = [0; 256];
static CTYPE_INIT: std::sync::Once = std::sync::Once::new();

extern "win64" fn pctype_func() -> *const u16 {
    CTYPE_INIT.call_once(|| {
        // SAFETY: initialise our own table once; no reference is formed.
        unsafe {
            let t = std::ptr::addr_of_mut!(CTYPE) as *mut u16;
            for i in 0..256u16 {
                let c = i as u8;
                let mut f = 0u16;
                if c.is_ascii_uppercase() {
                    f |= CT_UPPER;
                }
                if c.is_ascii_lowercase() {
                    f |= CT_LOWER;
                }
                if c.is_ascii_digit() {
                    f |= CT_DIGIT;
                }
                if matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                    f |= CT_SPACE;
                }
                if c == b' ' || c == b'\t' {
                    f |= CT_BLANK;
                }
                if c < 0x20 || c == 0x7f {
                    f |= CT_CONTROL;
                }
                if c.is_ascii_hexdigit() {
                    f |= CT_HEX;
                }
                if c.is_ascii_graphic() && !c.is_ascii_alphanumeric() {
                    f |= CT_PUNCT;
                }
                std::ptr::write_unaligned(t.add(i as usize), f);
            }
        }
    });
    // SAFETY: the table is initialised and lives for the process.
    unsafe { std::ptr::addr_of!(CTYPE) as *const u16 }
}

// --- CRT string/memory ---

unsafe extern "win64" fn strlen_fn(s: *const u8) -> usize {
    if s.is_null() {
        return 0;
    }
    // SAFETY: NUL-terminated by contract.
    unsafe { libc::strlen(s as *const libc::c_char) }
}

unsafe extern "win64" fn wcslen_fn(s: *const u16) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut n = 0;
    // SAFETY: NUL-terminated by contract.
    while unsafe { *s.add(n) } != 0 {
        n += 1;
    }
    n
}

unsafe extern "win64" fn strcmp_fn(a: *const u8, b: *const u8) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    // SAFETY: NUL-terminated by contract.
    unsafe { libc::strcmp(a as *const libc::c_char, b as *const libc::c_char) }
}

unsafe extern "win64" fn wcscmp_fn(a: *const u16, b: *const u16) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    let mut i = 0;
    loop {
        // SAFETY: NUL-terminated by contract.
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
        i += 1;
    }
}

unsafe extern "win64" fn stricmp_fn(a: *const u8, b: *const u8) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    let mut i = 0;
    loop {
        // SAFETY: NUL-terminated by contract.
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        let xl = (x as char).to_ascii_lowercase() as u8;
        let yl = (y as char).to_ascii_lowercase() as u8;
        if xl != yl || x == 0 {
            return xl as i32 - yl as i32;
        }
        i += 1;
    }
}

unsafe extern "win64" fn wcsicmp_fn(a: *const u16, b: *const u16) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    let mut i = 0;
    loop {
        // SAFETY: NUL-terminated by contract.
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        let xl = (x as u8).to_ascii_lowercase() as u16;
        let yl = (y as u8).to_ascii_lowercase() as u16;
        if xl != yl || x == 0 {
            return xl as i32 - yl as i32;
        }
        i += 1;
    }
}

unsafe extern "win64" fn strncmp_fn(a: *const u8, b: *const u8, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    // SAFETY: caller says up to n bytes.
    unsafe { libc::strncmp(a as *const libc::c_char, b as *const libc::c_char, n) }
}

unsafe extern "win64" fn wcsncmp_fn(a: *const u16, b: *const u16, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    for i in 0..n {
        // SAFETY: caller says up to n elements.
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        if x != y || x == 0 {
            return x as i32 - y as i32;
        }
    }
    0
}

unsafe extern "win64" fn strcpy_fn(d: *mut u8, s: *const u8) -> *mut u8 {
    if d.is_null() || s.is_null() {
        return d;
    }
    // SAFETY: caller guarantees capacity.
    unsafe { libc::strcpy(d as *mut libc::c_char, s as *const libc::c_char) as *mut u8 }
}

unsafe extern "win64" fn wcscpy_fn(d: *mut u16, s: *const u16) -> *mut u16 {
    if d.is_null() || s.is_null() {
        return d;
    }
    let mut i = 0;
    loop {
        // SAFETY: caller guarantees capacity.
        let c = unsafe { *s.add(i) };
        unsafe { *d.add(i) = c };
        if c == 0 {
            break;
        }
        i += 1;
    }
    d
}

unsafe extern "win64" fn strncpy_fn(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    if d.is_null() || s.is_null() {
        return d;
    }
    // SAFETY: caller guarantees capacity.
    unsafe { libc::strncpy(d as *mut libc::c_char, s as *const libc::c_char, n) as *mut u8 }
}

unsafe extern "win64" fn wcsncpy_fn(d: *mut u16, s: *const u16, n: usize) -> *mut u16 {
    if d.is_null() || s.is_null() {
        return d;
    }
    let mut i = 0;
    while i < n {
        // SAFETY: caller guarantees capacity.
        let c = unsafe { *s.add(i) };
        unsafe { *d.add(i) = c };
        if c == 0 {
            break;
        }
        i += 1;
    }
    while i < n {
        unsafe { *d.add(i) = 0 };
        i += 1;
    }
    d
}

unsafe extern "win64" fn strcat_fn(d: *mut u8, s: *const u8) -> *mut u8 {
    if d.is_null() || s.is_null() {
        return d;
    }
    // SAFETY: caller guarantees capacity.
    unsafe { libc::strcat(d as *mut libc::c_char, s as *const libc::c_char) as *mut u8 }
}

unsafe extern "win64" fn wcscat_fn(d: *mut u16, s: *const u16) -> *mut u16 {
    if d.is_null() || s.is_null() {
        return d;
    }
    let mut n = 0;
    // SAFETY: NUL-terminated.
    while unsafe { *d.add(n) } != 0 {
        n += 1;
    }
    let mut i = 0;
    loop {
        let c = unsafe { *s.add(i) };
        unsafe { *d.add(n + i) = c };
        if c == 0 {
            break;
        }
        i += 1;
    }
    d
}

unsafe extern "win64" fn memcpy_fn(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    if d.is_null() || s.is_null() || n == 0 {
        return d;
    }
    // SAFETY: caller guarantees ranges.
    unsafe { libc::memcpy(d as *mut libc::c_void, s as *const libc::c_void, n) as *mut u8 }
}

unsafe extern "win64" fn memmove_fn(d: *mut u8, s: *const u8, n: usize) -> *mut u8 {
    if d.is_null() || s.is_null() || n == 0 {
        return d;
    }
    // SAFETY: caller guarantees ranges.
    unsafe { libc::memmove(d as *mut libc::c_void, s as *const libc::c_void, n) as *mut u8 }
}

unsafe extern "win64" fn memset_fn(d: *mut u8, c: i32, n: usize) -> *mut u8 {
    if d.is_null() || n == 0 {
        return d;
    }
    // SAFETY: caller guarantees range.
    unsafe { libc::memset(d as *mut libc::c_void, c, n) as *mut u8 }
}

unsafe extern "win64" fn memcmp_fn(a: *const u8, b: *const u8, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return 0;
    }
    // SAFETY: caller guarantees ranges.
    unsafe { libc::memcmp(a as *const libc::c_void, b as *const libc::c_void, n) }
}

unsafe extern "win64" fn memchr_fn(s: *const u8, c: i32, n: usize) -> *mut u8 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: caller guarantees range.
    unsafe { libc::memchr(s as *const libc::c_void, c, n) as *mut u8 }
}

unsafe extern "win64" fn strchr_fn(s: *const u8, c: i32) -> *mut u8 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: NUL-terminated.
    unsafe { libc::strchr(s as *const libc::c_char, c) as *mut u8 }
}

unsafe extern "win64" fn strrchr_fn(s: *const u8, c: i32) -> *mut u8 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: NUL-terminated.
    unsafe { libc::strrchr(s as *const libc::c_char, c) as *mut u8 }
}

unsafe extern "win64" fn wcschr_fn(s: *const u16, c: u16) -> *mut u16 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    let mut i = 0;
    loop {
        let x = unsafe { *s.add(i) };
        if x == c {
            return unsafe { s.add(i) as *mut u16 };
        }
        if x == 0 {
            return std::ptr::null_mut();
        }
        i += 1;
    }
}

unsafe extern "win64" fn wcsrchr_fn(s: *const u16, c: u16) -> *mut u16 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    let mut last: *mut u16 = std::ptr::null_mut();
    let mut i = 0;
    loop {
        let x = unsafe { *s.add(i) };
        if x == c {
            last = unsafe { s.add(i) as *mut u16 };
        }
        if x == 0 {
            break;
        }
        i += 1;
    }
    last
}

unsafe extern "win64" fn strstr_fn(h: *const u8, n: *const u8) -> *mut u8 {
    if h.is_null() || n.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: NUL-terminated.
    unsafe { libc::strstr(h as *const libc::c_char, n as *const libc::c_char) as *mut u8 }
}

unsafe extern "win64" fn wcsstr_fn(h: *const u16, n: *const u16) -> *mut u16 {
    if h.is_null() || n.is_null() {
        return std::ptr::null_mut();
    }
    let nl = unsafe { wcslen_fn(n) };
    if nl == 0 {
        return h as *mut u16;
    }
    let mut i = 0;
    loop {
        let c = unsafe { *h.add(i) };
        if c == 0 {
            return std::ptr::null_mut();
        }
        let mut k = 0;
        let mut ok = true;
        while k < nl {
            let a = unsafe { *h.add(i + k) };
            let b = unsafe { *n.add(k) };
            if a != b || a == 0 {
                ok = false;
                break;
            }
            k += 1;
        }
        if ok {
            return unsafe { h.add(i) as *mut u16 };
        }
        i += 1;
    }
}

unsafe extern "win64" fn wcsdup_fn(s: *const u16) -> *mut u16 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    let n = unsafe { wcslen_fn(s) };
    // SAFETY: malloc for n+1 wide chars.
    let p = unsafe { libc::malloc((n + 1) * 2) } as *mut u16;
    if p.is_null() {
        return p;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(s, p, n);
        *p.add(n) = 0;
    }
    p
}

unsafe extern "win64" fn strdup_fn(s: *const u8) -> *mut u8 {
    if s.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: NUL-terminated; strdup allocates.
    unsafe { libc::strdup(s as *const libc::c_char) as *mut u8 }
}

// --- Xbox console shims: D3D12.X init + XMem allocators ---

extern "win64" fn d3d12_configure_vm(_a: usize, _b: u32) -> i32 {
    0
}

unsafe extern "win64" fn xmem_alloc(size: usize, _attrs: u32) -> *mut u8 {
    // SAFETY: zeroed host allocation.
    unsafe { libc::calloc(1, size.max(1)) as *mut u8 }
}

unsafe extern "win64" fn xmem_free(p: *mut u8, _attrs: u32) {
    if !p.is_null() {
        // SAFETY: pointer from xmem_alloc.
        unsafe { libc::free(p as *mut libc::c_void) };
    }
}

unsafe extern "win64" fn xmem_virtual_alloc(
    addr: *mut u8,
    size: usize,
    _alloc_type: u32,
    _prot: u32,
) -> *mut u8 {
    // SAFETY: anonymous RW mapping.
    let p = unsafe {
        libc::mmap(
            addr as *mut libc::c_void,
            size.max(1),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    if p == libc::MAP_FAILED {
        std::ptr::null_mut()
    } else {
        p as *mut u8
    }
}

extern "win64" fn xmem_zero() -> usize {
    0
}
extern "win64" fn xmem_false() -> i32 {
    0
}

// --- Windows sync objects on Condvars ---

const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const WAIT_FAILED: u32 = 0xFFFF_FFFF;
const INFINITE: u32 = 0xFFFF_FFFF;

const K_EVENT_MANUAL: u8 = 0;
const K_EVENT_AUTO: u8 = 1;
const K_SEMAPHORE: u8 = 2;
const K_MUTEX: u8 = 3;

struct SyncObj {
    kind: u8,
    count: std::sync::Mutex<i64>,
    cv: std::sync::Condvar,
}

fn new_obj(kind: u8, initial: i64) -> usize {
    let o = Box::new(SyncObj {
        kind,
        count: std::sync::Mutex::new(initial),
        cv: std::sync::Condvar::new(),
    });
    Box::into_raw(o) as usize
}

unsafe fn obj<'a>(h: usize) -> Option<&'a SyncObj> {
    if h == 0 {
        return None;
    }
    // SAFETY: handles we created are leaked Box<SyncObj>.
    Some(unsafe { &*(h as *const SyncObj) })
}

unsafe extern "win64" fn create_event_w(
    _sa: *mut u8,
    manual: i32,
    initial: i32,
    _name: *const u16,
) -> usize {
    new_obj(
        if manual != 0 { K_EVENT_MANUAL } else { K_EVENT_AUTO },
        if initial != 0 { 1 } else { 0 },
    )
}
unsafe extern "win64" fn create_event_a(
    _sa: *mut u8,
    manual: i32,
    initial: i32,
    _name: *const u8,
) -> usize {
    unsafe { create_event_w(std::ptr::null_mut(), manual, initial, std::ptr::null()) }
}
unsafe extern "win64" fn create_semaphore(
    _sa: *mut u8,
    initial: i32,
    _max: i32,
    _name: *const u16,
    _flags: u32,
    _access: u32,
) -> usize {
    new_obj(K_SEMAPHORE, initial.max(0) as i64)
}
unsafe extern "win64" fn create_semaphore_w(
    _sa: *mut u8,
    initial: i32,
    _max: i32,
    _name: *const u16,
) -> usize {
    new_obj(K_SEMAPHORE, initial.max(0) as i64)
}
unsafe extern "win64" fn create_mutex_w(
    _sa: *mut u8,
    initial_owner: i32,
    _name: *const u16,
) -> usize {
    new_obj(K_MUTEX, if initial_owner != 0 { 0 } else { 1 })
}
unsafe extern "win64" fn create_mutex_a(
    _sa: *mut u8,
    initial_owner: i32,
    _name: *const u8,
) -> usize {
    unsafe { create_mutex_w(std::ptr::null_mut(), initial_owner, std::ptr::null()) }
}

unsafe extern "win64" fn wait_single(h: usize, ms: u32) -> u32 {
    let Some(o) = (unsafe { obj(h) }) else {
        return WAIT_FAILED;
    };
    let mut c = o.count.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if *c > 0 {
            if o.kind == K_EVENT_MANUAL {
                // stays signalled
            } else {
                *c -= 1;
            }
            return WAIT_OBJECT_0;
        }
        if ms == 0 {
            return WAIT_TIMEOUT;
        }
        if ms == INFINITE {
            c = o.cv.wait(c).unwrap_or_else(|e| e.into_inner());
        } else {
            let (g, t) = o
                .cv
                .wait_timeout(c, std::time::Duration::from_millis(ms as u64))
                .unwrap_or_else(|e| e.into_inner());
            c = g;
            if t.timed_out() && *c == 0 {
                return WAIT_TIMEOUT;
            }
        }
    }
}
unsafe extern "win64" fn wait_single_ex(h: usize, ms: u32, _alertable: i32) -> u32 {
    unsafe { wait_single(h, ms) }
}

unsafe extern "win64" fn set_event(h: usize) -> i32 {
    if let Some(o) = unsafe { obj(h) } {
        let mut c = o.count.lock().unwrap_or_else(|e| e.into_inner());
        *c = 1;
        o.cv.notify_all();
        1
    } else {
        0
    }
}
unsafe extern "win64" fn reset_event(h: usize) -> i32 {
    if let Some(o) = unsafe { obj(h) } {
        let mut c = o.count.lock().unwrap_or_else(|e| e.into_inner());
        *c = 0;
        1
    } else {
        0
    }
}
unsafe extern "win64" fn release_semaphore(h: usize, count: i32, prev: *mut i32) -> i32 {
    if let Some(o) = unsafe { obj(h) } {
        let mut c = o.count.lock().unwrap_or_else(|e| e.into_inner());
        if !prev.is_null() {
            unsafe { *prev = *c as i32 };
        }
        *c += count.max(0) as i64;
        o.cv.notify_all();
        1
    } else {
        0
    }
}
unsafe extern "win64" fn release_mutex(h: usize) -> i32 {
    if let Some(o) = unsafe { obj(h) } {
        let mut c = o.count.lock().unwrap_or_else(|e| e.into_inner());
        *c = 1;
        o.cv.notify_all();
        1
    } else {
        0
    }
}

unsafe extern "win64" fn get_logical_processor_information(buf: *mut u8, len: *mut u32) -> i32 {
    if len.is_null() {
        return 0;
    }
    let n = std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(1)
        .min(64);
    let need = (n * 32) as u32;
    let have = unsafe { *len };
    if buf.is_null() || have < need {
        unsafe { *len = need };
        set_last_error(122); // ERROR_INSUFFICIENT_BUFFER
        return 0;
    }
    for i in 0..n {
        let p = unsafe { buf.add(i * 32) };
        unsafe {
            std::ptr::write_bytes(p, 0, 32);
            std::ptr::write_unaligned(p as *mut u64, 1u64 << i);
            *p.add(8) = 0; // RelationProcessorCore
        }
    }
    unsafe { *len = need };
    1
}

// --- CRT math (Windows x64 passes floats in XMM0). ---

extern "win64" fn sinf_fn(x: f32) -> f32 { x.sin() }
extern "win64" fn cosf_fn(x: f32) -> f32 { x.cos() }
extern "win64" fn tanf_fn(x: f32) -> f32 { x.tan() }
extern "win64" fn asinf_fn(x: f32) -> f32 { x.asin() }
extern "win64" fn acosf_fn(x: f32) -> f32 { x.acos() }
extern "win64" fn atanf_fn(x: f32) -> f32 { x.atan() }
extern "win64" fn atan2f_fn(y: f32, x: f32) -> f32 { y.atan2(x) }
extern "win64" fn sqrtf_fn(x: f32) -> f32 { x.sqrt() }
extern "win64" fn powf_fn(x: f32, y: f32) -> f32 { x.powf(y) }
extern "win64" fn expf_fn(x: f32) -> f32 { x.exp() }
extern "win64" fn logf_fn(x: f32) -> f32 { x.ln() }
extern "win64" fn log2f_fn(x: f32) -> f32 { x.log2() }
extern "win64" fn log10f_fn(x: f32) -> f32 { x.log10() }
extern "win64" fn fabsf_fn(x: f32) -> f32 { x.abs() }
extern "win64" fn floorf_fn(x: f32) -> f32 { x.floor() }
extern "win64" fn ceilf_fn(x: f32) -> f32 { x.ceil() }
extern "win64" fn roundf_fn(x: f32) -> f32 { x.round() }
extern "win64" fn truncf_fn(x: f32) -> f32 { x.trunc() }
extern "win64" fn fmodf_fn(x: f32, y: f32) -> f32 { x % y }
extern "win64" fn hypotf_fn(x: f32, y: f32) -> f32 { x.hypot(y) }

extern "win64" fn sin_fn(x: f64) -> f64 { x.sin() }
extern "win64" fn cos_fn(x: f64) -> f64 { x.cos() }
extern "win64" fn tan_fn(x: f64) -> f64 { x.tan() }
extern "win64" fn atan2_fn(y: f64, x: f64) -> f64 { y.atan2(x) }
extern "win64" fn sqrt_fn(x: f64) -> f64 { x.sqrt() }
extern "win64" fn pow_fn(x: f64, y: f64) -> f64 { x.powf(y) }
extern "win64" fn exp_fn(x: f64) -> f64 { x.exp() }
extern "win64" fn log_fn(x: f64) -> f64 { x.ln() }
extern "win64" fn fabs_fn(x: f64) -> f64 { x.abs() }
extern "win64" fn floor_fn(x: f64) -> f64 { x.floor() }
extern "win64" fn ceil_fn(x: f64) -> f64 { x.ceil() }
extern "win64" fn fmod_fn(x: f64, y: f64) -> f64 { x % y }

extern "win64" fn exp2f_fn(x: f32) -> f32 { x.exp2() }
extern "win64" fn exp2_fn(x: f64) -> f64 { x.exp2() }
extern "win64" fn log1pf_fn(x: f32) -> f32 { x.ln_1p() }
extern "win64" fn expm1f_fn(x: f32) -> f32 { x.exp_m1() }
extern "win64" fn copysignf_fn(x: f32, y: f32) -> f32 { x.copysign(y) }
extern "win64" fn copysign_fn(x: f64, y: f64) -> f64 { x.copysign(y) }
extern "win64" fn ldexpf_fn(x: f32, e: i32) -> f32 {
    (x as f64 * 2f64.powi(e)) as f32
}
unsafe extern "win64" fn frexpf_fn(x: f32, e: *mut i32) -> f32 {
    if e.is_null() {
        return x;
    }
    if x == 0.0 || !x.is_finite() {
        unsafe { *e = 0 };
        return x;
    }
    let ax = x.abs();
    if ax < f32::MIN_POSITIVE {
        // subnormal: scale up, then adjust the exponent
        let v = unsafe { frexpf_fn(ax * (1u64 << 25) as f32, e) };
        unsafe { *e -= 25 };
        return v.copysign(x);
    }
    let bits = ax.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32;
    unsafe { *e = exp - 126 };
    let mant = f32::from_bits((bits & 0x807f_ffff) | 0x3f00_0000);
    mant.copysign(x)
}
unsafe extern "win64" fn modff_fn(x: f32, ip: *mut f32) -> f32 {
    let i = x.trunc();
    if !ip.is_null() {
        unsafe { *ip = i };
    }
    x - i
}
extern "win64" fn nearbyintf_fn(x: f32) -> f32 {
    x.round_ties_even()
}
extern "win64" fn rintf_fn(x: f32) -> f32 {
    x.round_ties_even()
}
extern "win64" fn fmaxf_fn(x: f32, y: f32) -> f32 { x.max(y) }
extern "win64" fn fminf_fn(x: f32, y: f32) -> f32 { x.min(y) }
extern "win64" fn cbrtf_fn(x: f32) -> f32 { x.cbrt() }
extern "win64" fn sinhf_fn(x: f32) -> f32 { x.sinh() }
extern "win64" fn coshf_fn(x: f32) -> f32 { x.cosh() }
extern "win64" fn tanhf_fn(x: f32) -> f32 { x.tanh() }

// --- CRT time ---

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

unsafe extern "win64" fn time64_fn(out: *mut i64) -> i64 {
    let t = now_secs();
    if !out.is_null() {
        unsafe { *out = t };
    }
    t
}
unsafe extern "win64" fn time_fn(out: *mut i64) -> i64 {
    unsafe { time64_fn(out) }
}
extern "win64" fn difftime64_fn(a: i64, b: i64) -> f64 {
    (a - b) as f64
}

static mut TM_STATIC: libc::tm = libc::tm {
    tm_sec: 0,
    tm_min: 0,
    tm_hour: 0,
    tm_mday: 0,
    tm_mon: 0,
    tm_year: 0,
    tm_wday: 0,
    tm_yday: 0,
    tm_isdst: 0,
    tm_gmtoff: 0,
    tm_zone: std::ptr::null(),
};

unsafe extern "win64" fn gmtime64_fn(t: *const i64) -> *mut libc::tm {
    if t.is_null() {
        return std::ptr::null_mut();
    }
    let p = std::ptr::addr_of_mut!(TM_STATIC);
    let r = unsafe { libc::gmtime_r(t, p) };
    if r.is_null() {
        std::ptr::null_mut()
    } else {
        p
    }
}
unsafe extern "win64" fn gmtime64_s_fn(tm: *mut libc::tm, t: *const i64) -> i32 {
    if tm.is_null() || t.is_null() {
        return 22;
    }
    let r = unsafe { libc::gmtime_r(t, tm) };
    if r.is_null() {
        22
    } else {
        0
    }
}
unsafe extern "win64" fn localtime64_s_fn(tm: *mut libc::tm, t: *const i64) -> i32 {
    if tm.is_null() || t.is_null() {
        return 22;
    }
    let r = unsafe { libc::localtime_r(t, tm) };
    if r.is_null() {
        22
    } else {
        0
    }
}
unsafe extern "win64" fn mktime64_fn(tm: *mut libc::tm) -> i64 {
    if tm.is_null() {
        return -1;
    }
    unsafe { libc::mktime(tm) as i64 }
}
unsafe extern "win64" fn mkgmtime64_fn(tm: *mut libc::tm) -> i64 {
    if tm.is_null() {
        return -1;
    }
    unsafe { libc::timegm(tm) as i64 }
}

#[repr(C)]
struct Timeb64 {
    time: i64,
    millitm: u16,
    timezone: u16,
    dstflag: u16,
}

unsafe extern "win64" fn ftime64_fn(out: *mut Timeb64) -> i32 {
    if out.is_null() {
        return -1;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    unsafe {
        (*out).time = now.as_secs() as i64;
        (*out).millitm = now.subsec_millis() as u16;
        (*out).timezone = 0;
        (*out).dstflag = 0;
    }
    0
}

unsafe extern "win64" fn strftime_fn(
    buf: *mut u8,
    max: usize,
    fmt: *const u8,
    tm: *const libc::tm,
) -> usize {
    if buf.is_null() || fmt.is_null() || tm.is_null() {
        return 0;
    }
    unsafe {
        libc::strftime(
            buf as *mut libc::c_char,
            max,
            fmt as *const libc::c_char,
            tm,
        )
    }
}

unsafe extern "win64" fn rand_s_fn(out: *mut u32) -> i32 {
    if out.is_null() {
        return 22;
    }
    let mut v: u32 = 0;
    // SAFETY: getrandom fills the buffer; fall back to a simple mix.
    let n = unsafe { libc::getrandom(&mut v as *mut u32 as *mut libc::c_void, 4, 0) };
    if n != 4 || v == 0 {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        v = (t as u32) ^ ((t >> 32) as u32).rotate_left(17) ^ std::process::id();
        v = v.wrapping_mul(2654435761).max(1);
    }
    unsafe { *out = v };
    0
}

unsafe extern "win64" fn qsort_fn(base: *mut u8, n: usize, size: usize, cmp: usize) {
    if base.is_null() || n < 2 || size == 0 || cmp == 0 {
        return;
    }
    // SAFETY: comparator is a Windows x64 function pointer.
    let f: unsafe extern "win64" fn(*const u8, *const u8) -> i32 = unsafe { std::mem::transmute(cmp) };
    let mut tmp = vec![0u8; size];
    for i in 1..n {
        let mut j = i;
        while j > 0 {
            let a = unsafe { base.add((j - 1) * size) };
            let b = unsafe { base.add(j * size) };
            let ord = unsafe { f(a, b) };
            if ord <= 0 {
                break;
            }
            unsafe {
                std::ptr::copy_nonoverlapping(a, tmp.as_mut_ptr(), size);
                std::ptr::copy_nonoverlapping(b, a, size);
                std::ptr::copy_nonoverlapping(tmp.as_ptr(), b, size);
            }
            j -= 1;
        }
    }
}

unsafe extern "win64" fn bsearch_fn(
    key: *const u8,
    base: *const u8,
    n: usize,
    size: usize,
    cmp: usize,
) -> *mut u8 {
    if key.is_null() || base.is_null() || n == 0 || size == 0 || cmp == 0 {
        return std::ptr::null_mut();
    }
    // SAFETY: comparator is a Windows x64 function pointer.
    let f: unsafe extern "win64" fn(*const u8, *const u8) -> i32 = unsafe { std::mem::transmute(cmp) };
    let mut lo = 0usize;
    let mut hi = n;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let p = unsafe { base.add(mid * size) };
        let ord = unsafe { f(key, p) };
        if ord == 0 {
            return p as *mut u8;
        } else if ord < 0 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    std::ptr::null_mut()
}

// --- app lifecycle (PSM) ---

unsafe extern "win64" fn register_app_state(
    _callback: usize,
    _context: usize,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        // SAFETY: caller provides room for a registration handle.
        unsafe { *out = 1 };
    }
    1
}
unsafe extern "win64" fn unregister_app_state(_registration: usize) -> i32 {
    1
}
unsafe extern "win64" fn get_current_app_state(out: *mut i32) -> i32 {
    if !out.is_null() {
        // SAFETY: caller provides room for the state.
        unsafe { *out = 2 }; // APPSTATE_RUNNING
    }
    1
}

unsafe extern "win64" fn register_app_constrained(
    _callback: usize,
    _context: usize,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe { *out = 1 };
    }
    1
}

// --- Winsock bootstrap ---

fn ws_ordinal(o: u16) -> Option<usize> {
    let f: *const () = match o {
        115 => wsa_startup as *const (),
        116 => wsa_cleanup as *const (),
        111 => wsa_get_last_error as *const (),
        112 => wsa_set_last_error as *const (),
        _ => return None,
    };
    Some(f as usize)
}

thread_local! {
    static WSA_ERR: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

unsafe extern "win64" fn wsa_startup(_version: u16, data: *mut u8) -> i32 {
    if !data.is_null() {
        // SAFETY: WSADATA is 400 bytes; zero then fill the version words.
        unsafe {
            std::ptr::write_bytes(data, 0, 400);
            std::ptr::write_unaligned(data as *mut u16, 0x0202);
            std::ptr::write_unaligned(data.add(2) as *mut u16, 0x0202);
            let desc = b"vi-loader winsock\0";
            std::ptr::copy_nonoverlapping(desc.as_ptr(), data.add(4), desc.len());
        }
    }
    0
}
extern "win64" fn wsa_cleanup() -> i32 {
    0
}
extern "win64" fn wsa_get_last_error() -> i32 {
    WSA_ERR.with(|e| e.get())
}
extern "win64" fn wsa_set_last_error(e: i32) {
    WSA_ERR.with(|c| c.set(e));
}

// --- threads ---

struct ThreadObj {
    // Must stay first: WaitForSingleObject treats the handle as a SyncObj.
    sync: SyncObj,
    id: u32,
    done: std::sync::Mutex<bool>,
}

static NEXT_THREAD_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

unsafe extern "win64" fn create_thread(
    _sa: *mut u8,
    _stack: usize,
    start: usize,
    param: *mut u8,
    _flags: u32,
    tid_out: *mut u32,
) -> usize {
    let id = NEXT_THREAD_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let obj = Box::new(ThreadObj {
        sync: SyncObj {
            kind: K_EVENT_MANUAL,
            count: std::sync::Mutex::new(0),
            cv: std::sync::Condvar::new(),
        },
        id,
        done: std::sync::Mutex::new(false),
    });
    let handle = Box::into_raw(obj) as usize;
    let h = handle;
    let param_v = param as usize;

    std::thread::spawn(move || {
        let _ = crate::teb::new_thread_teb();
        crate::notify_thread_attach();
        // SAFETY: start is the title's thread entry (Windows x64 ABI).
        let f: unsafe extern "win64" fn(*mut u8) -> u32 = unsafe { std::mem::transmute(start) };
        let _ = unsafe { f(param_v as *mut u8) };
        // SAFETY: `h` is the leaked ThreadObj above.
        let o = unsafe { &*(h as *const ThreadObj) };
        {
            let mut d = o.done.lock().unwrap_or_else(|e| e.into_inner());
            *d = true;
        }
        let mut c = o.sync.count.lock().unwrap_or_else(|e| e.into_inner());
        *c = 1;
        o.sync.cv.notify_all();
    });

    THREAD_HANDLES
        .get_or_init(|| std::sync::Mutex::new(Vec::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((id, handle));

    if !tid_out.is_null() {
        // SAFETY: caller-provided out pointer.
        unsafe { *tid_out = id };
    }
    handle
}

extern "win64" fn close_handle(_h: usize) -> i32 {
    1
}

unsafe extern "win64" fn get_exit_code_thread(h: usize, out: *mut u32) -> i32 {
    if out.is_null() {
        return 0;
    }
    let Some(o) = (unsafe { obj(h) }) else {
        return 0;
    };
    let done = *o.count.lock().unwrap_or_else(|e| e.into_inner()) > 0;
    // SAFETY: caller-provided out pointer.
    unsafe { *out = if done { 0 } else { 259 } }; // STILL_ACTIVE
    1
}

unsafe extern "win64" fn get_thread_id(h: usize) -> u32 {
    // SAFETY: thread handles point at ThreadObj whose SyncObj is first.
    unsafe { (*(h as *const ThreadObj)).id }
}

extern "win64" fn thread_priority_ok(_h: usize, _p: i32) -> i32 {
    1
}
extern "win64" fn thread_priority_get(_h: usize) -> i32 {
    0
}
extern "win64" fn resume_thread(_h: usize) -> u32 {
    1
}

extern "win64" fn one() -> u32 {
    1
}
extern "win64" fn zero() -> u32 {
    0
}
extern "win64" fn active_processor_count(_group: u16) -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
}

#[repr(C)]
pub struct GroupAffinity {
    pub mask: u64,
    pub group: u16,
    pub reserved: [u16; 3],
}

unsafe extern "win64" fn get_thread_group_affinity(_h: usize, out: *mut GroupAffinity) -> i32 {
    if out.is_null() {
        return 0;
    }
    let n = std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(1)
        .min(64) as u64;
    // SAFETY: caller provides a GROUP_AFFINITY.
    unsafe {
        (*out).mask = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
        (*out).group = 0;
        (*out).reserved = [0; 3];
    }
    1
}

unsafe extern "win64" fn get_boost(_h: usize, out: *mut i32) -> i32 {
    if !out.is_null() {
        unsafe { *out = 0 };
    }
    1
}

unsafe fn write_wide(s: &str, buf: *mut u16, count: i32) -> i32 {
    let v: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    if buf.is_null() || count < v.len() as i32 {
        return 0;
    }
    // SAFETY: caller provides `count` wide chars.
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), buf, v.len()) };
    v.len() as i32
}

unsafe extern "win64" fn get_user_geo(buf: *mut u16, count: i32) -> i32 {
    unsafe { write_wide("US", buf, count) }
}
unsafe extern "win64" fn get_user_locale_name(buf: *mut u16, count: i32) -> i32 {
    unsafe { write_wide("en-US", buf, count) }
}

fn ordinal_symbol(dll: &str, o: u16) -> Option<usize> {
    let l = dll.to_ascii_lowercase();
    let f: *const () = match l.as_str() {
        "ws2_32.dll" => return ws_ordinal(o),
        "gameinput.dll" => match o {
            1 => gameinput_create as *const (),
            _ => return None,
        },
        _ => return None,
    };
    Some(f as usize)
}

unsafe extern "win64" fn gameinput_create(out: *mut *mut u8) -> i32 {
    if out.is_null() {
        return 0x8007_0057_u32 as i32; // E_INVALIDARG
    }
    let obj = Box::new(GiObject { vtable: gi_vtable() });
    // SAFETY: caller provides room for the interface pointer.
    unsafe { *out = Box::into_raw(obj) as *mut u8 };
    eprintln!("gdk: GameInputCreate -> stub IGameInput");
    0
}

// --- GameInput: permissive COM stub ---

#[repr(C)]
struct GiObject {
    vtable: *const usize,
}

extern "win64" fn gi_query(_this: *mut u8, _iid: *const u8, _out: *mut *mut u8) -> i32 {
    0x8000_4002_u32 as i32 // E_NOINTERFACE
}
extern "win64" fn gi_addref(_this: *mut u8) -> u32 {
    1
}
extern "win64" fn gi_release(_this: *mut u8) -> u32 {
    1
}
extern "win64" fn gi_missing(_this: *mut u8, _a: usize, _b: usize, _c: usize) -> i32 {
    eprintln!("gdk: GameInput method (stub) -> S_OK");
    0
}

fn gi_vtable() -> *const usize {
    static V: OnceLock<Box<[usize; 32]>> = OnceLock::new();
    let v = V.get_or_init(|| {
        let mut a = [gi_missing as *const () as usize; 32];
        a[0] = gi_query as *const () as usize;
        a[1] = gi_addref as *const () as usize;
        a[2] = gi_release as *const () as usize;
        Box::new(a)
    });
    v.as_ptr()
}

unsafe extern "win64" fn strtok_s_fn(
    s: *mut u8,
    delim: *const u8,
    context: *mut *mut u8,
) -> *mut u8 {
    if delim.is_null() || context.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: strtok_r contract; the caller supplies the context pointer.
    unsafe {
        libc::strtok_r(
            s as *mut libc::c_char,
            delim as *const libc::c_char,
            context as *mut *mut libc::c_char,
        ) as *mut u8
    }
}
unsafe extern "win64" fn strnlen_fn(s: *const u8, max: usize) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut n = 0;
    while n < max {
        if unsafe { *s.add(n) } == 0 {
            break;
        }
        n += 1;
    }
    n
}
unsafe extern "win64" fn strspn_fn(s: *const u8, accept: *const u8) -> usize {
    if s.is_null() || accept.is_null() {
        return 0;
    }
    unsafe { libc::strspn(s as *const libc::c_char, accept as *const libc::c_char) }
}
unsafe extern "win64" fn strcspn_fn(s: *const u8, reject: *const u8) -> usize {
    if s.is_null() || reject.is_null() {
        return 0;
    }
    unsafe { libc::strcspn(s as *const libc::c_char, reject as *const libc::c_char) }
}
unsafe extern "win64" fn strpbrk_fn(s: *const u8, accept: *const u8) -> *mut u8 {
    if s.is_null() || accept.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { libc::strpbrk(s as *const libc::c_char, accept as *const libc::c_char) as *mut u8 }
}

unsafe extern "win64" fn strnicmp_fn(a: *const u8, b: *const u8, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    for i in 0..n {
        let x = unsafe { *a.add(i) };
        let y = unsafe { *b.add(i) };
        let xl = (x as char).to_ascii_lowercase() as u8;
        let yl = (y as char).to_ascii_lowercase() as u8;
        if xl != yl || x == 0 {
            return xl as i32 - yl as i32;
        }
    }
    0
}
unsafe extern "win64" fn wcsnicmp_fn(a: *const u16, b: *const u16, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return if a == b { 0 } else { 1 };
    }
    for i in 0..n {
        let x = unsafe { *a.add(i) };
        let y = unsafe { *b.add(i) };
        let xl = (x as u8).to_ascii_lowercase() as u16;
        let yl = (y as u8).to_ascii_lowercase() as u16;
        if xl != yl || x == 0 {
            return xl as i32 - yl as i32;
        }
    }
    0
}

unsafe extern "win64" fn dstorage_get_factory(_iid: *const u8, out: *mut *mut u8) -> i32 {
    if !out.is_null() {
        unsafe { *out = std::ptr::null_mut() };
    }
    // E_FAIL for now: report through XErrorReport rather than crash.
    0x8000_4005_u32 as i32
}

static THREAD_HANDLES: OnceLock<std::sync::Mutex<Vec<(u32, usize)>>> = OnceLock::new();

unsafe extern "win64" fn open_thread(_access: u32, _inherit: i32, id: u32) -> usize {
    let Some(list) = THREAD_HANDLES.get() else {
        return 0;
    };
    list.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(tid, _)| *tid == id)
        .map(|(_, h)| *h)
        .unwrap_or(0)
}

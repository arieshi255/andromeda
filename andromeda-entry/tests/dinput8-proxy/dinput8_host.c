#define COBJMACROS
#include <d3d11.h>
#include <dinput.h>
#include <dxgi.h>
#include <stdint.h>
#include <stdio.h>
#include <tlhelp32.h>
#include <wchar.h>
#include <windows.h>

typedef struct AndromedaStatus {
    unsigned int struct_size;
    unsigned int abi_version;
    unsigned int state;
    unsigned int error_code;
} AndromedaStatus;

typedef unsigned int (WINAPI *AndromedaQueryStatusFn)(AndromedaStatus *status);
typedef HRESULT (WINAPI *DirectInput8CreateFn)(HINSTANCE, DWORD, const GUID *, LPVOID *, IUnknown *);
typedef HRESULT (WINAPI *DllCanUnloadNowFn)(void);
typedef HRESULT (WINAPI *DllGetClassObjectFn)(const GUID *, const GUID *, LPVOID *);
typedef const DIDATAFORMAT *(WINAPI *GetdfDIJoystickFn)(void);

static LRESULT CALLBACK host_window_proc(HWND window, UINT message, WPARAM wparam, LPARAM lparam)
{
    if (message == WM_DESTROY) {
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(window, message, wparam, lparam);
}

static void print_hresult(const char *label, HRESULT result)
{
    printf("%s hr=0x%08lx\n", label, (unsigned long)result);
    fflush(stdout);
}

static int system_dinput8_path(wchar_t *path, size_t capacity)
{
    UINT length = GetSystemDirectoryW(path, (UINT)capacity);
    if (length == 0 || length + 1 + wcslen(L"dinput8.dll") + 1 > capacity) {
        return 1;
    }
    path[length] = L'\\';
    wcscpy(path + length + 1, L"dinput8.dll");
    return 0;
}

static HMODULE load_system_dinput8(const wchar_t *path)
{
    return LoadLibraryW(path);
}

static int assert_cold_backend_absent(const wchar_t *expected_path)
{
    HANDLE snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, GetCurrentProcessId());
    MODULEENTRY32W module = {0};
    int found = 0;
    BOOL first;
    if (snapshot == INVALID_HANDLE_VALUE) {
        fprintf(stderr, "cold-backend-enumeration-failed error=%lu\n", (unsigned long)GetLastError());
        return 42;
    }
    module.dwSize = sizeof(module);
    first = Module32FirstW(snapshot, &module);
    if (!first) {
        DWORD error = GetLastError();
        CloseHandle(snapshot);
        fprintf(stderr, "cold-backend-enumeration-failed stage=first error=%lu\n", (unsigned long)error);
        return 42;
    }
    for (;;) {
        if (_wcsicmp(module.szExePath, expected_path) == 0) {
            printf("cold-backend-present actual=%ls expected=%ls\n", module.szExePath, expected_path);
            found = 1;
            break;
        }
        if (!Module32NextW(snapshot, &module)) {
            DWORD error = GetLastError();
            if (error != ERROR_NO_MORE_FILES) {
                CloseHandle(snapshot);
                fprintf(stderr, "cold-backend-enumeration-failed stage=next error=%lu\n", (unsigned long)error);
                return 42;
            }
            break;
        }
    }
    CloseHandle(snapshot);
    if (found) {
        fflush(stdout);
        return 41;
    }
    printf("cold-backend-absent expected=%ls\n", expected_path);
    fflush(stdout);
    return 0;
}

static void *lookup(HMODULE module, const char *name)
{
    return (void *)(uintptr_t)GetProcAddress(module, name);
}

static int query_status(AndromedaQueryStatusFn query, const char *label, AndromedaStatus *status)
{
    unsigned int result;
    status->struct_size = 16;
    status->abi_version = 1;
    status->state = 0;
    status->error_code = 0;
    result = query(status);
    printf("%s result=%u state=%u error=%u\n", label, result, status->state, status->error_code);
    fflush(stdout);
    return result == 0 ? 0 : 1;
}

static int create_and_release(DirectInput8CreateFn create, HINSTANCE instance, const char *label)
{
    IDirectInput8W *input = NULL;
    HRESULT result = create(instance, DIRECTINPUT_VERSION, &IID_IDirectInput8W, (LPVOID *)&input, NULL);
    print_hresult(label, result);
    if (FAILED(result) || input == NULL) {
        return 1;
    }
    IDirectInput8_Release(input);
    return 0;
}

static int forwarding_controls(HINSTANCE instance, HMODULE proxy, DirectInput8CreateFn proxy_create)
{
    wchar_t system_path[MAX_PATH];
    HMODULE genuine_module;
    DirectInput8CreateFn genuine_create;
    DllGetClassObjectFn genuine_class;
    DllGetClassObjectFn proxy_class = (DllGetClassObjectFn)lookup(proxy, "DllGetClassObject");
    GetdfDIJoystickFn genuine_getdf;
    GetdfDIJoystickFn proxy_getdf = (GetdfDIJoystickFn)lookup(proxy, "GetdfDIJoystick");
    GUID bad_iid = {0x1f2e3d4c, 0x5b6a, 0x7988, {0x90, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67}};
    IDirectInput8W *genuine_input = NULL;
    IDirectInput8W *proxy_input = NULL;
    HRESULT genuine_result;
    HRESULT proxy_result;
    LPVOID genuine_object = NULL;
    LPVOID proxy_object = NULL;
    const DIDATAFORMAT *genuine_format;
    const DIDATAFORMAT *proxy_format;
    DWORD genuine_error;
    DWORD proxy_error;

    if (system_dinput8_path(system_path, sizeof(system_path) / sizeof(system_path[0])) != 0) {
        fprintf(stderr, "forwarding control failure module=system32\\dinput8.dll export=GetSystemDirectoryW handle=NULL\n");
        return 1;
    }
    genuine_module = load_system_dinput8(system_path);
    if (genuine_module == NULL) {
        fprintf(stderr, "forwarding control failure module=system32\\dinput8.dll export=LoadLibraryW handle=NULL\n");
        return 1;
    }
    if (proxy_create == NULL) {
        fprintf(stderr, "forwarding control failure module=dinput8.dll export=DirectInput8Create handle=%p\n", (void *)proxy);
        FreeLibrary(genuine_module);
        return 1;
    }
    if (proxy_class == NULL) {
        fprintf(stderr, "forwarding control failure module=dinput8.dll export=DllGetClassObject handle=%p\n", (void *)proxy);
        FreeLibrary(genuine_module);
        return 1;
    }
    if (proxy_getdf == NULL) {
        fprintf(stderr, "forwarding control failure module=dinput8.dll export=GetdfDIJoystick handle=%p\n", (void *)proxy);
        FreeLibrary(genuine_module);
        return 1;
    }
    genuine_create = (DirectInput8CreateFn)lookup(genuine_module, "DirectInput8Create");
    genuine_class = (DllGetClassObjectFn)lookup(genuine_module, "DllGetClassObject");
    genuine_getdf = (GetdfDIJoystickFn)lookup(genuine_module, "GetdfDIJoystick");
    if (genuine_create == NULL || genuine_class == NULL) {
        fprintf(stderr, "forwarding control failure module=system32\\dinput8.dll export=required-control handle=%p\n",
                (void *)genuine_module);
        FreeLibrary(genuine_module);
        return 1;
    }

    genuine_result = genuine_create(instance, DIRECTINPUT_VERSION, &IID_IDirectInput8W,
                                    (LPVOID *)&genuine_input, NULL);
    proxy_result = proxy_create(instance, DIRECTINPUT_VERSION, &IID_IDirectInput8W,
                                (LPVOID *)&proxy_input, NULL);
    print_hresult("genuine DirectInput8Create valid", genuine_result);
    print_hresult("proxy DirectInput8Create valid", proxy_result);
    if (genuine_result != proxy_result || FAILED(proxy_result) || genuine_input == NULL || proxy_input == NULL) {
        fprintf(stderr, "valid DirectInput8Create forwarding mismatch\n");
        if (genuine_input != NULL) IDirectInput8_Release(genuine_input);
        if (proxy_input != NULL) IDirectInput8_Release(proxy_input);
        FreeLibrary(genuine_module);
        return 1;
    }
    IDirectInput8_Release(genuine_input);
    IDirectInput8_Release(proxy_input);

    genuine_result = genuine_create(instance, 0, &IID_IDirectInput8W, &genuine_object, NULL);
    proxy_result = proxy_create(instance, 0, &IID_IDirectInput8W, &proxy_object, NULL);
    print_hresult("genuine DirectInput8Create invalid-version", genuine_result);
    print_hresult("proxy DirectInput8Create invalid-version", proxy_result);
    if (genuine_result != proxy_result || genuine_object != NULL || proxy_object != NULL) {
        fprintf(stderr, "invalid-version forwarding mismatch\n");
        FreeLibrary(genuine_module);
        return 1;
    }

    genuine_object = NULL;
    proxy_object = NULL;
    genuine_result = genuine_create(instance, DIRECTINPUT_VERSION, &bad_iid, &genuine_object, NULL);
    proxy_result = proxy_create(instance, DIRECTINPUT_VERSION, &bad_iid, &proxy_object, NULL);
    print_hresult("genuine DirectInput8Create bad-IID", genuine_result);
    print_hresult("proxy DirectInput8Create bad-IID", proxy_result);
    if (genuine_result != proxy_result || genuine_object != NULL || proxy_object != NULL) {
        fprintf(stderr, "bad-IID forwarding mismatch\n");
        FreeLibrary(genuine_module);
        return 1;
    }

    genuine_result = genuine_class(&GUID_NULL, &IID_IUnknown, &genuine_object);
    proxy_result = proxy_class(&GUID_NULL, &IID_IUnknown, &proxy_object);
    print_hresult("genuine DllGetClassObject", genuine_result);
    print_hresult("proxy DllGetClassObject", proxy_result);
    if (genuine_result != proxy_result || genuine_object != NULL || proxy_object != NULL) {
        fprintf(stderr, "DllGetClassObject forwarding mismatch\n");
        FreeLibrary(genuine_module);
        return 1;
    }

    SetLastError(ERROR_SUCCESS);
    genuine_format = genuine_getdf == NULL ? NULL : genuine_getdf();
    genuine_error = genuine_getdf == NULL ? ERROR_PROC_NOT_FOUND : GetLastError();
    SetLastError(ERROR_SUCCESS);
    proxy_format = proxy_getdf();
    proxy_error = GetLastError();
    printf("GetdfDIJoystick genuine=%p/%lu proxy=%p/%lu\n", (void *)genuine_format,
           (unsigned long)genuine_error, (void *)proxy_format, (unsigned long)proxy_error);
    if (genuine_format != NULL || proxy_format != NULL || proxy_error != ERROR_PROC_NOT_FOUND) {
        fprintf(stderr, "expected Wine GetdfDIJoystick limitation was not preserved\n");
        FreeLibrary(genuine_module);
        return 1;
    }

    if (GetProcAddress(proxy, "DllRegisterServer") == NULL ||
        GetProcAddress(proxy, "DllUnregisterServer") == NULL) {
        fprintf(stderr, "registration export missing from positive proxy\n");
        FreeLibrary(genuine_module);
        return 1;
    }
    FreeLibrary(genuine_module);
    return 0;
}

static int wait_for_ready(AndromedaQueryStatusFn query)
{
    for (unsigned int attempt = 0; attempt != 300; ++attempt) {
        AndromedaStatus status;
        if (query_status(query, "status", &status) != 0) {
            return 31;
        }
        if (status.state == 2) {
            return 0;
        }
        if (status.state == 3) {
            return 31;
        }
        Sleep(50);
    }
    fprintf(stderr, "proxy did not become ready\n");
    return 31;
}

static int wait_for_failed_payload(AndromedaQueryStatusFn query)
{
    for (unsigned int attempt = 0; attempt != 300; ++attempt) {
        AndromedaStatus status;
        if (query_status(query, "status", &status) != 0) {
            return 31;
        }
        if (status.state == 3 && status.error_code == 2) {
            return 0;
        }
        if (status.state == 2) {
            fprintf(stderr, "payload-missing unexpectedly reached Ready\n");
            return 31;
        }
        Sleep(50);
    }
    fprintf(stderr, "payload-missing did not reach FailedResident/PayloadLoad\n");
    return 31;
}

static int cold_first_proxy_call(DirectInput8CreateFn create, HINSTANCE instance)
{
    IDirectInput8W *input = NULL;
    HRESULT result = create(instance, DIRECTINPUT_VERSION, &IID_IDirectInput8W, (LPVOID *)&input, NULL);
    printf("cold-first-proxy DirectInput8Create hr=0x%08lx interface=%p\n", (unsigned long)result, (void *)input);
    fflush(stdout);
    if (FAILED(result) || input == NULL) {
        return 1;
    }
    IDirectInput8_Release(input);
    return 0;
}

typedef struct HostGraphics {
    HWND window;
    ID3D11Device *device;
    ID3D11DeviceContext *context;
    IDXGISwapChain *swap_chain;
} HostGraphics;

static void destroy_graphics(HostGraphics *graphics)
{
    if (graphics->swap_chain != NULL) {
        IDXGISwapChain_Release(graphics->swap_chain);
    }
    if (graphics->context != NULL) {
        ID3D11DeviceContext_Release(graphics->context);
    }
    if (graphics->device != NULL) {
        ID3D11Device_Release(graphics->device);
    }
    if (graphics->window != NULL) {
        DestroyWindow(graphics->window);
    }
    graphics->swap_chain = NULL;
    graphics->context = NULL;
    graphics->device = NULL;
    graphics->window = NULL;
}

static int create_graphics(HostGraphics *graphics)
{
    const wchar_t class_name[] = L"AndromedaDInput8ProxyHost";
    WNDCLASSW window_class = {0};
    DXGI_SWAP_CHAIN_DESC description = {0};
    D3D_FEATURE_LEVEL level;
    HRESULT graphics_result;

    window_class.lpfnWndProc = host_window_proc;
    window_class.hInstance = GetModuleHandleW(NULL);
    window_class.lpszClassName = class_name;
    if (RegisterClassW(&window_class) == 0) {
        return 21;
    }
    graphics->window = CreateWindowExW(0, class_name, L"Andromeda DInput8 proxy host", WS_OVERLAPPEDWINDOW,
                                      0, 0, 640, 480, NULL, NULL, window_class.hInstance, NULL);
    if (graphics->window == NULL) {
        return 22;
    }
    ShowWindow(graphics->window, SW_SHOW);

    description.BufferDesc.Width = 640;
    description.BufferDesc.Height = 480;
    description.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    description.SampleDesc.Count = 1;
    description.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    description.BufferCount = 2;
    description.OutputWindow = graphics->window;
    description.Windowed = TRUE;
    description.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;
    graphics_result = D3D11CreateDeviceAndSwapChain(NULL, D3D_DRIVER_TYPE_HARDWARE, NULL, 0, NULL, 0,
                                                     D3D11_SDK_VERSION, &description, &graphics->swap_chain,
                                                     &graphics->device, &level, &graphics->context);
    if (FAILED(graphics_result)) {
        print_hresult("D3D11CreateDeviceAndSwapChain", graphics_result);
        destroy_graphics(graphics);
        return 23;
    }
    return 0;
}

static int present_graphics(HostGraphics *graphics, const char *label)
{
    HRESULT present = IDXGISwapChain_Present(graphics->swap_chain, 1, 0);
    if (FAILED(present)) {
        print_hresult(label == NULL ? "Present" : label, present);
        return 24;
    }
    if (label != NULL) {
        printf("%s hr=0x%08lx\n", label, (unsigned long)present);
        fflush(stdout);
    }
    return 0;
}

static int run_graphics(AndromedaQueryStatusFn query, int payload_missing)
{
    HostGraphics graphics = {0};
    if (create_graphics(&graphics) != 0) {
        return 23;
    }
    for (unsigned int frame = 0; frame != 120; ++frame) {
        MSG message;
        while (PeekMessageW(&message, NULL, 0, 0, PM_REMOVE)) {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if (present_graphics(&graphics, NULL) != 0) {
            destroy_graphics(&graphics);
            return 24;
        }
    }
    if (payload_missing) {
        printf("backend=D3D11 frames=120 presents=120 directinput=true startup=failed-resident payload=absent\n");
    } else {
        printf("backend=D3D11 frames=120 presents=120 directinput=true startup=ready\n");
    }
    fflush(stdout);
    destroy_graphics(&graphics);
    {
        AndromedaStatus status;
        if (query_status(query, "post-present status", &status) != 0) {
            return 31;
        }
        if (payload_missing) {
            return status.state == 3 && status.error_code == 2 ? 0 : 31;
        }
        return status.state == 2 ? 0 : 31;
    }
}

static int run_late_activation(AndromedaQueryStatusFn query, HINSTANCE instance,
                               HMODULE proxy, DirectInput8CreateFn proxy_create)
{
    HostGraphics graphics = {0};
    AndromedaStatus status;

    if (create_graphics(&graphics) != 0) {
        return 23;
    }
    printf("real-swapchain-before-activation swapchain=%p device=%p probe=false\n",
           (void *)graphics.swap_chain, (void *)graphics.device);
    fflush(stdout);
    if (query_status(query, "late pre-create status", &status) != 0 || status.state != 0) {
        fprintf(stderr, "late capture was not Idle after real swapchain creation\n");
        destroy_graphics(&graphics);
        return 25;
    }
    printf("late-real-swapchain-created\n");
    fflush(stdout);
    if (present_graphics(&graphics, "pre-activation-present") != 0) {
        destroy_graphics(&graphics);
        return 24;
    }
    if (query_status(query, "late first-present status", &status) != 0 || status.state != 0) {
        fprintf(stderr, "late capture activated before the first real Present\n");
        destroy_graphics(&graphics);
        return 26;
    }
    printf("late-first-present-idle\n");
    fflush(stdout);
    if (cold_first_proxy_call(proxy_create, instance) != 0) {
        destroy_graphics(&graphics);
        return 20;
    }
    printf("late-directinput-first-activation\n");
    fflush(stdout);
    if (wait_for_ready(query) != 0) {
        destroy_graphics(&graphics);
        return 31;
    }
    printf("startupReadyexistingChain state=2\n");
    fflush(stdout);
    if (forwarding_controls(instance, proxy, proxy_create) != 0) {
        destroy_graphics(&graphics);
        return 13;
    }
    for (unsigned int frame = 0; frame != 120; ++frame) {
        MSG message;
        while (PeekMessageW(&message, NULL, 0, 0, PM_REMOVE)) {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if (present_graphics(&graphics, NULL) != 0) {
            destroy_graphics(&graphics);
            return 24;
        }
    }
    printf("backend=D3D11 frames=120 presents=120 directinput=true startup=ready late=true\n");
    fflush(stdout);
    destroy_graphics(&graphics);
    if (query_status(query, "post-present status", &status) != 0 || status.state != 2) {
        return 31;
    }
    return 0;
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE previous, PWSTR command_line, int show)
{
    HMODULE proxy;
    wchar_t system_path[MAX_PATH];
    AndromedaQueryStatusFn query;
    DirectInput8CreateFn proxy_create;
    DllCanUnloadNowFn can_unload;
    AndromedaStatus status;
    int expect_idle = command_line != NULL && wcsstr(command_line, L"--expect-idle") != NULL;
    int expect_payload_missing = command_line != NULL && wcsstr(command_line, L"--expect-payload-missing") != NULL;
    int preload_backend = command_line != NULL && wcsstr(command_line, L"--preload-backend") != NULL;
    int late_activation = command_line != NULL && wcsstr(command_line, L"--late-activation") != NULL;
    (void)previous;
    (void)show;

    if (system_dinput8_path(system_path, sizeof(system_path) / sizeof(system_path[0])) != 0) {
        fprintf(stderr, "cold-backend-path-failed\n");
        return 40;
    }
    proxy = GetModuleHandleW(L"dinput8.dll");
    query = (AndromedaQueryStatusFn)lookup(proxy, "AndromedaQueryStatus");
    /* Keep the production-name import live: this ordinary call must load the
       proxy before main, while QueryStatus is still expected to report Idle. */
    proxy_create = DirectInput8Create;
    if (proxy == NULL || query == NULL || proxy_create == NULL) {
        if (proxy == NULL) {
            fprintf(stderr, "required proxy export missing module=dinput8.dll export=<module> handle=NULL\n");
        } else if (query == NULL) {
            fprintf(stderr, "required proxy export missing module=dinput8.dll export=AndromedaQueryStatus handle=%p\n",
                    (void *)proxy);
        } else {
            fprintf(stderr, "required proxy export missing module=dinput8.dll export=DirectInput8Create handle=%p\n",
                    (void *)proxy);
        }
        return 10;
    }
    if (preload_backend && load_system_dinput8(system_path) == NULL) {
        fprintf(stderr, "preload-backend-failed path=%ls error=%lu\n", system_path, (unsigned long)GetLastError());
        return 40;
    }
    {
        int cold_status = assert_cold_backend_absent(system_path);
        if (cold_status != 0) {
            return cold_status;
        }
    }
    if (query_status(query, "pre-directinput status", &status) != 0 || status.state != 0) {
        fprintf(stderr, "proxy was not Idle before DirectInput8Create\n");
        return 11;
    }

    if (late_activation) {
        return run_late_activation(query, instance, proxy, proxy_create);
    }

    if (cold_first_proxy_call(proxy_create, instance) != 0) {
        return 20;
    }
    if (expect_idle) {
        if (create_and_release(proxy_create, instance, "baseline DirectInput8Create #1") != 0 ||
            create_and_release(proxy_create, instance, "baseline DirectInput8Create #2") != 0 ||
            query_status(query, "post-directinput baseline status", &status) != 0 || status.state != 0) {
            fprintf(stderr, "baseline forwarding did not remain Idle\n");
            return 12;
        }
        printf("startup=idle-no-activation directinput=true payload=absent\n");
        fflush(stdout);
        return 0;
    }

    if (forwarding_controls(instance, proxy, proxy_create) != 0) {
        return 13;
    }
    if (create_and_release(proxy_create, instance, "proxy DirectInput8Create repeated #1") != 0 ||
        create_and_release(proxy_create, instance, "proxy DirectInput8Create repeated #2") != 0) {
        return 17;
    }
    can_unload = (DllCanUnloadNowFn)lookup(proxy, "DllCanUnloadNow");
    if (can_unload == NULL || can_unload() != S_FALSE) {
        fprintf(stderr, "pinned proxy did not report S_FALSE\n");
        return 14;
    }
    HMODULE extra_reference = LoadLibraryW(L"dinput8.dll");
    if (extra_reference == NULL) {
        fprintf(stderr, "ordinary proxy LoadLibrary reference failed\n");
        return 15;
    }
    FreeLibrary(extra_reference);
    if (can_unload() != S_FALSE) {
        fprintf(stderr, "proxy was not callable after an ordinary unload attempt\n");
        return 16;
    }
    if (expect_payload_missing) {
        if (wait_for_failed_payload(query) != 0) {
            return 31;
        }
        return run_graphics(query, 1);
    }
    if (wait_for_ready(query) != 0) {
        return 31;
    }
    return run_graphics(query, 0);
}

#include <stdint.h>

__attribute__((import_module("light_cljs_host"), import_name("now_ms")))
extern double light_cljs_js_now_ms(void);

__attribute__((import_module("light_cljs_host"), import_name("host_engine")))
extern int32_t light_cljs_js_engine(uint32_t *out_ptr, uint32_t *out_len);

__attribute__((import_module("light_cljs_host"), import_name("host_open")))
extern int32_t light_cljs_js_open(
    uint64_t session,
    const uint8_t *services_ptr,
    uint32_t services_len,
    uint32_t *err_ptr,
    uint32_t *err_len
);

__attribute__((import_module("light_cljs_host"), import_name("host_call")))
extern int32_t light_cljs_js_call(
    uint64_t session,
    const uint8_t *name_ptr,
    uint32_t name_len,
    const uint8_t *args_ptr,
    uint32_t args_len,
    uint32_t *out_ptr,
    uint32_t *out_len
);

__attribute__((import_module("light_cljs_host"), import_name("host_install")))
extern int32_t light_cljs_js_install(
    uint64_t session,
    const uint8_t *name_ptr,
    uint32_t name_len,
    uint64_t index,
    int32_t strings,
    uint32_t *err_ptr,
    uint32_t *err_len
);

__attribute__((import_module("light_cljs_host"), import_name("host_close")))
extern void light_cljs_js_close(uint64_t session);

double light_cljs_wasm_now_ms(void) {
    return light_cljs_js_now_ms();
}

int32_t light_cljs_wasm_engine(uint32_t *out_ptr, uint32_t *out_len) {
    return light_cljs_js_engine(out_ptr, out_len);
}

int32_t light_cljs_wasm_open(
    uint64_t session,
    const uint8_t *services_ptr,
    uint32_t services_len,
    uint32_t *err_ptr,
    uint32_t *err_len
) {
    return light_cljs_js_open(session, services_ptr, services_len, err_ptr, err_len);
}

int32_t light_cljs_wasm_call(
    uint64_t session,
    const uint8_t *name_ptr,
    uint32_t name_len,
    const uint8_t *args_ptr,
    uint32_t args_len,
    uint32_t *out_ptr,
    uint32_t *out_len
) {
    return light_cljs_js_call(session, name_ptr, name_len, args_ptr, args_len, out_ptr, out_len);
}

int32_t light_cljs_wasm_install(
    uint64_t session,
    const uint8_t *name_ptr,
    uint32_t name_len,
    uint64_t index,
    int32_t strings,
    uint32_t *err_ptr,
    uint32_t *err_len
) {
    return light_cljs_js_install(session, name_ptr, name_len, index, strings, err_ptr, err_len);
}

void light_cljs_wasm_close(uint64_t session) {
    light_cljs_js_close(session);
}

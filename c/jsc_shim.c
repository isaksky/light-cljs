// macOS JavaScriptCore.framework differential oracle shim for light-cljs.
// Loaded only on macOS via `Ffi.macos { frameworks: ["JavaScriptCore"] }`.
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t (*light_cljs_jsc_serve_fn)(
    uint64_t session,
    uint64_t index,
    int32_t strings,
    const char *req_ptr,
    size_t req_len,
    char **out_ptr,
    size_t *out_len
);

char *light_cljs_jsc_alloc_out(size_t n) {
    if (n == 0) return NULL;
    return (char *)malloc(n);
}

void light_cljs_jsc_free(void *p) {
    free(p);
}

static char *dup_bytes(const char *src, size_t len, size_t *out_len) {
    if (len == 0) {
        if (out_len) *out_len = 0;
        return NULL;
    }
    char *buf = (char *)malloc(len);
    if (!buf) {
        if (out_len) *out_len = 0;
        return NULL;
    }
    memcpy(buf, src, len);
    if (out_len) *out_len = len;
    return buf;
}

static void set_err(char **err_out, size_t *err_len, const char *msg) {
    if (!err_out || !err_len) return;
    size_t n = strlen(msg);
    *err_out = dup_bytes(msg, n, err_len);
}

#if defined(__APPLE__)
__attribute__((weak))
int32_t light_cljs_jsc_serve_cb(
    uint64_t session,
    uint64_t index,
    int32_t strings,
    const char *req_ptr,
    size_t req_len,
    char **out_ptr,
    size_t *out_len
) {
    (void)session;
    (void)index;
    (void)strings;
    (void)req_ptr;
    (void)req_len;
    set_err(out_ptr, out_len, "JSC serve callback not linked");
    return 1;
}
#endif

#if defined(__APPLE__)
#include <JavaScriptCore/JavaScriptCore.h>
#include <math.h>
#include <pthread.h>

typedef struct {
    uint64_t id;
    JSGlobalContextRef ctx;
    JSObjectRef services;
    JSObjectRef call_fn;
} JscSession;

typedef struct {
    uint64_t session_id;
    uint64_t index;
    int32_t strings;
} JscCallbackCtx;

static pthread_mutex_t g_lock = PTHREAD_MUTEX_INITIALIZER;
static JscSession *g_sessions = NULL;
static size_t g_sessions_len = 0;
static size_t g_sessions_cap = 0;
static JSClassRef g_cb_class = NULL;

static char *js_str_to_utf8(JSContextRef ctx, JSStringRef js_str, size_t *out_len) {
    size_t max_bytes = JSStringGetMaximumUTF8CStringSize(js_str);
    char *tmp = (char *)malloc(max_bytes);
    if (!tmp) {
        *out_len = 0;
        return NULL;
    }
    size_t written = JSStringGetUTF8CString(js_str, tmp, max_bytes);
    if (written > 0 && tmp[written - 1] == '\0') written -= 1;
    char *res = dup_bytes(tmp, written, out_len);
    free(tmp);
    return res;
}

static JSStringRef utf8_to_js_str(const char *s, size_t len) {
    char *tmp = (char *)malloc(len + 1);
    if (!tmp) return JSStringCreateWithUTF8CString("");
    if (len > 0) memcpy(tmp, s, len);
    tmp[len] = '\0';
    JSStringRef r = JSStringCreateWithUTF8CString(tmp);
    free(tmp);
    return r;
}

static char *js_val_to_utf8(JSContextRef ctx, JSValueRef val, size_t *out_len) {
    JSValueRef exc = NULL;
    JSStringRef s = JSValueToStringCopy(ctx, val, &exc);
    if (!s || exc) {
        if (s) JSStringRelease(s);
        return dup_bytes("[object Object]", 15, out_len);
    }
    char *out = js_str_to_utf8(ctx, s, out_len);
    JSStringRelease(s);
    return out;
}

static JscSession *find_session_locked(uint64_t id) {
    for (size_t i = 0; i < g_sessions_len; i++) {
        if (g_sessions[i].id == id) return &g_sessions[i];
    }
    return NULL;
}

static void cb_finalize(JSObjectRef obj) {
    JscCallbackCtx *data = (JscCallbackCtx *)JSObjectGetPrivate(obj);
    free(data);
}

static JSValueRef cb_invoke(
    JSContextRef ctx,
    JSObjectRef fn,
    JSObjectRef this_obj,
    size_t argc,
    const JSValueRef argv[],
    JSValueRef *exc
) {
    (void)this_obj;
    JscCallbackCtx *data = (JscCallbackCtx *)JSObjectGetPrivate(fn);
    if (!data || !light_cljs_jsc_serve_cb) {
        JSStringRef m = JSStringCreateWithUTF8CString("compiler session expired");
        *exc = JSValueMakeString(ctx, m);
        JSStringRelease(m);
        return JSValueMakeUndefined(ctx);
    }
    char *req = NULL;
    size_t req_len = 0;
    if (data->strings) {
        if (argc < 1 || !JSValueIsString(ctx, argv[0])) {
            JSStringRef m = JSStringCreateWithUTF8CString("TypeError: compiler service expects a string");
            *exc = JSValueMakeString(ctx, m);
            JSStringRelease(m);
            return JSValueMakeUndefined(ctx);
        }
        JSStringRef rs = JSValueToStringCopy(ctx, argv[0], exc);
        if (!rs || *exc) {
            if (rs) JSStringRelease(rs);
            return JSValueMakeUndefined(ctx);
        }
        req = js_str_to_utf8(ctx, rs, &req_len);
        JSStringRelease(rs);
    } else {
        double d = argc >= 1 ? JSValueToNumber(ctx, argv[0], exc) : -1.0;
        if (*exc || !isfinite(d) || d < 0.0 || floor(d) != d || d > 9007199254740991.0) {
            JSStringRef m = JSStringCreateWithUTF8CString("Error: invalid compiler unit service ID");
            *exc = JSValueMakeString(ctx, m);
            JSStringRelease(m);
            return JSValueMakeUndefined(ctx);
        }
        req = js_val_to_utf8(ctx, argv[0], &req_len);
    }
    char *ans = NULL;
    size_t ans_len = 0;
    int32_t rc = light_cljs_jsc_serve_cb(data->session_id, data->index, data->strings, req ? req : "", req_len, &ans, &ans_len);
    free(req);
    JSStringRef jans = utf8_to_js_str(ans ? ans : "", ans_len);
    free(ans);
    if (rc != 0) {
        JSValueRef args[1] = { JSValueMakeString(ctx, jans) };
        JSStringRelease(jans);
        JSValueRef eobj = JSObjectMakeError(ctx, 1, args, NULL);
        *exc = eobj ? eobj : args[0];
        return JSValueMakeUndefined(ctx);
    }
    JSValueRef out = JSValueMakeString(ctx, jans);
    JSStringRelease(jans);
    return out;
}

static const char *HELPER_JS =
    "((services, name, argsJson) => {"
    "  const special = v => v !== v || v === Infinity || v === -Infinity || Object.is(v, -0);"
    "  const replace = (_k, v) => (typeof v === 'number' && special(v) ? { $n: Object.is(v, -0) ? '-0' : String(v) } : v);"
    "  const revive = (_k, v) => (v !== null && typeof v === 'object' && !Array.isArray(v) && '$n' in v ? Number(v.$n) : v);"
    "  const parsed = argsJson.includes('\"$n\"') ? JSON.parse(argsJson, revive) : JSON.parse(argsJson);"
    "  const res = services[name](...parsed);"
    "  services.checkBridge();"
    "  return JSON.stringify(res ?? null, replace);"
    "})";

int32_t light_cljs_jsc_open(uint64_t session_id, const char *services, size_t len, char **err_out, size_t *err_len) {
    JSGlobalContextRef ctx = JSGlobalContextCreate(NULL);
    if (!ctx) {
        set_err(err_out, err_len, "failed to create JavaScriptCore context");
        return 1;
    }
    JSStringRef helper_src = JSStringCreateWithUTF8CString(HELPER_JS);
    JSValueRef exc = NULL;
    JSValueRef helper_val = JSEvaluateScript(ctx, helper_src, NULL, NULL, 1, &exc);
    JSStringRelease(helper_src);
    if (!helper_val || exc || !JSValueIsObject(ctx, helper_val)) {
        if (exc) *err_out = js_val_to_utf8(ctx, exc, err_len);
        else set_err(err_out, err_len, "failed to initialize JSC helper");
        JSGlobalContextRelease(ctx);
        return 1;
    }
    JSObjectRef call_fn = JSValueToObject(ctx, helper_val, NULL);
    JSStringRef svc_src = utf8_to_js_str(services, len);
    JSValueRef svc_val = JSEvaluateScript(ctx, svc_src, NULL, NULL, 1, &exc);
    JSStringRelease(svc_src);
    if (!svc_val || exc || !JSValueIsObject(ctx, svc_val)) {
        if (exc) *err_out = js_val_to_utf8(ctx, exc, err_len);
        else set_err(err_out, err_len, "failed to evaluate macro host services in JSC");
        JSGlobalContextRelease(ctx);
        return 1;
    }
    JSObjectRef svc_obj = JSValueToObject(ctx, svc_val, NULL);
    JSValueProtect(ctx, call_fn);
    JSValueProtect(ctx, svc_obj);
    pthread_mutex_lock(&g_lock);
    if (g_sessions_len == g_sessions_cap) {
        size_t next_cap = g_sessions_cap == 0 ? 8 : g_sessions_cap * 2;
        JscSession *next = (JscSession *)realloc(g_sessions, next_cap * sizeof(JscSession));
        if (!next) {
            pthread_mutex_unlock(&g_lock);
            JSValueUnprotect(ctx, call_fn);
            JSValueUnprotect(ctx, svc_obj);
            JSGlobalContextRelease(ctx);
            set_err(err_out, err_len, "out of memory");
            return 1;
        }
        g_sessions = next;
        g_sessions_cap = next_cap;
    }
    g_sessions[g_sessions_len++] = (JscSession){ .id = session_id, .ctx = ctx, .services = svc_obj, .call_fn = call_fn };
    pthread_mutex_unlock(&g_lock);
    return 0;
}

int32_t light_cljs_jsc_call(
    uint64_t session_id,
    const char *name,
    size_t name_len,
    const char *args,
    size_t args_len,
    char **out_ptr,
    size_t *out_len
) {
    pthread_mutex_lock(&g_lock);
    JscSession *s = find_session_locked(session_id);
    if (!s) {
        pthread_mutex_unlock(&g_lock);
        set_err(out_ptr, out_len, "JSC session not found");
        return 1;
    }
    JSGlobalContextRef ctx = s->ctx;
    JSObjectRef svc = s->services;
    JSObjectRef fn = s->call_fn;
    pthread_mutex_unlock(&g_lock);

    JSStringRef jname = utf8_to_js_str(name, name_len);
    JSStringRef jargs = utf8_to_js_str(args, args_len);
    JSValueRef argv[3] = { svc, JSValueMakeString(ctx, jname), JSValueMakeString(ctx, jargs) };
    JSStringRelease(jname);
    JSStringRelease(jargs);
    JSValueRef exc = NULL;
    JSValueRef res = JSObjectCallAsFunction(ctx, fn, NULL, 3, argv, &exc);
    if (exc || !res) {
        *out_ptr = exc ? js_val_to_utf8(ctx, exc, out_len) : dup_bytes("JSC call failed", 15, out_len);
        return 1;
    }
    *out_ptr = js_val_to_utf8(ctx, res, out_len);
    return 0;
}

int32_t light_cljs_jsc_install(
    uint64_t session_id,
    const char *name,
    size_t name_len,
    uint64_t index,
    int32_t strings,
    char **err_out,
    size_t *err_len
) {
    pthread_mutex_lock(&g_lock);
    if (!g_cb_class) {
        JSClassDefinition def = kJSClassDefinitionEmpty;
        def.callAsFunction = cb_invoke;
        def.finalize = cb_finalize;
        g_cb_class = JSClassCreate(&def);
    }
    JscSession *s = find_session_locked(session_id);
    if (!s) {
        pthread_mutex_unlock(&g_lock);
        set_err(err_out, err_len, "JSC session not found");
        return 1;
    }
    JSGlobalContextRef ctx = s->ctx;
    JSClassRef cls = g_cb_class;
    pthread_mutex_unlock(&g_lock);

    JscCallbackCtx *data = (JscCallbackCtx *)malloc(sizeof(JscCallbackCtx));
    if (!data) {
        set_err(err_out, err_len, "out of memory");
        return 1;
    }
    *data = (JscCallbackCtx){ .session_id = session_id, .index = index, .strings = strings };
    JSObjectRef fn = JSObjectMake(ctx, cls, data);
    JSStringRef jname = utf8_to_js_str(name, name_len);
    JSValueRef exc = NULL;
    JSObjectSetProperty(ctx, JSContextGetGlobalObject(ctx), jname, fn, kJSPropertyAttributeNone, &exc);
    JSStringRelease(jname);
    if (exc) {
        *err_out = js_val_to_utf8(ctx, exc, err_len);
        return 1;
    }
    return 0;
}

void light_cljs_jsc_close(uint64_t session_id) {
    pthread_mutex_lock(&g_lock);
    JscSession found = {0};
    int have = 0;
    for (size_t i = 0; i < g_sessions_len; i++) {
        if (g_sessions[i].id == session_id) {
            found = g_sessions[i];
            g_sessions[i] = g_sessions[--g_sessions_len];
            have = 1;
            break;
        }
    }
    pthread_mutex_unlock(&g_lock);
    if (have) {
        JSValueUnprotect(found.ctx, found.services);
        JSValueUnprotect(found.ctx, found.call_fn);
        JSGlobalContextRelease(found.ctx);
    }
}

uint64_t light_cljs_jsc_eval_new(void) {
    JSGlobalContextRef ctx = JSGlobalContextCreate(NULL);
    if (!ctx) return 0;
    const char *init =
        "globalThis.__lightOut = []; globalThis.__lightErr = [];"
        "globalThis.console = {"
        "  log: (...a) => globalThis.__lightOut.push(a.map(String).join(' ') + '\\n'),"
        "  info: (...a) => globalThis.__lightOut.push(a.map(String).join(' ') + '\\n'),"
        "  warn: (...a) => globalThis.__lightErr.push(a.map(String).join(' ') + '\\n'),"
        "  error: (...a) => globalThis.__lightErr.push(a.map(String).join(' ') + '\\n')"
        "};";
    JSStringRef s = JSStringCreateWithUTF8CString(init);
    JSEvaluateScript(ctx, s, NULL, NULL, 1, NULL);
    JSStringRelease(s);
    return (uint64_t)(uintptr_t)ctx;
}

int32_t light_cljs_jsc_eval_script(uint64_t handle, const char *src, size_t len, char **out_ptr, size_t *out_len) {
    JSGlobalContextRef ctx = (JSGlobalContextRef)(uintptr_t)handle;
    if (!ctx) {
        set_err(out_ptr, out_len, "JSC eval context is closed");
        return 1;
    }
    JSStringRef jsrc = utf8_to_js_str(src, len);
    JSValueRef exc = NULL;
    JSValueRef res = JSEvaluateScript(ctx, jsrc, NULL, NULL, 1, &exc);
    JSStringRelease(jsrc);
    if (exc || !res) {
        *out_ptr = exc ? js_val_to_utf8(ctx, exc, out_len) : dup_bytes("JSC eval failed", 15, out_len);
        return 1;
    }
    *out_ptr = js_val_to_utf8(ctx, res, out_len);
    return 0;
}

void light_cljs_jsc_eval_close(uint64_t handle) {
    JSGlobalContextRef ctx = (JSGlobalContextRef)(uintptr_t)handle;
    if (ctx) JSGlobalContextRelease(ctx);
}
#else
int32_t light_cljs_jsc_open(uint64_t id, const char *s, size_t l, char **eo, size_t *el) {
    (void)id; (void)s; (void)l;
    set_err(eo, el, "JavaScriptCore is only available on macOS");
    return 1;
}
int32_t light_cljs_jsc_call(uint64_t id, const char *n, size_t nl, const char *a, size_t al, char **op, size_t *ol) {
    (void)id; (void)n; (void)nl; (void)a; (void)al;
    set_err(op, ol, "JavaScriptCore is only available on macOS");
    return 1;
}
int32_t light_cljs_jsc_install(uint64_t id, const char *n, size_t nl, uint64_t idx, int32_t st, char **eo, size_t *el) {
    (void)id; (void)n; (void)nl; (void)idx; (void)st;
    set_err(eo, el, "JavaScriptCore is only available on macOS");
    return 1;
}
void light_cljs_jsc_close(uint64_t id) { (void)id; }
uint64_t light_cljs_jsc_eval_new(void) { return 0; }
int32_t light_cljs_jsc_eval_script(uint64_t h, const char *s, size_t l, char **op, size_t *ol) {
    (void)h; (void)s; (void)l;
    set_err(op, ol, "JavaScriptCore is only available on macOS");
    return 1;
}
void light_cljs_jsc_eval_close(uint64_t h) { (void)h; }
#endif

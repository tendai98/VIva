// Variadic UCRT formatting entry points, called by the title with the
// Windows x64 ABI (ms_abi). Arguments are read from the Windows va_list,
// which on x64 is a pointer to 8-byte argument slots.

#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <ctype.h>
#include <unistd.h>
#include <zlib.h>

#define MS __attribute__((ms_abi))

typedef struct {
    const char *p;
} Args;

static uint64_t take(Args *a) {
    uint64_t v;
    memcpy(&v, a->p, 8);
    a->p += 8;
    return v;
}

static __thread char *g_buf;
static __thread size_t g_len;
static __thread size_t g_cap;

static void ensure(size_t extra) {
    if (g_len + extra + 1 > g_cap) {
        size_t cap = g_cap ? g_cap : 256;
        while (cap < g_len + extra + 1) cap *= 2;
        g_buf = realloc(g_buf, cap);
        g_cap = cap;
    }
}

static void emit(char c) {
    ensure(1);
    g_buf[g_len++] = c;
}

static void emits(const char *s) {
    while (*s) emit(*s++);
}

static void emit_wchar(uint32_t w) {
    // ASCII passthrough; non-ASCII becomes '?' (logs are ASCII in practice).
    if (w < 0x80) emit((char)w);
    else emit('?');
}

static void put_wide(const uint16_t *ws) {
    if (!ws) { emits("(null)"); return; }
    while (*ws) emit_wchar(*ws++);
}

static void put_narrow(const char *s) {
    emits(s ? s : "(null)");
}

static void format_narrow(const char *fmt, Args *a) {
    const char *p = fmt;
    while (*p) {
        if (*p != '%') { emit(*p++); continue; }
        p++;
        char prefix[64];
        size_t pi = 0;
        prefix[pi++] = '%';
        while (*p && strchr("-+ #0'", *p) && pi + 2 < sizeof(prefix)) prefix[pi++] = *p++;
        if (*p == '*') {
            int w = (int)take(a);
            pi += (size_t)snprintf(prefix + pi, sizeof(prefix) - pi, "%d", w);
            p++;
        } else {
            while (isdigit((unsigned char)*p) && pi + 2 < sizeof(prefix)) prefix[pi++] = *p++;
        }
        if (*p == '.') {
            prefix[pi++] = *p++;
            if (*p == '*') {
                int pr = (int)take(a);
                pi += (size_t)snprintf(prefix + pi, sizeof(prefix) - pi, "%d", pr);
                p++;
            } else {
                while (isdigit((unsigned char)*p) && pi + 2 < sizeof(prefix)) prefix[pi++] = *p++;
            }
        }
        int lcount = 0;
        while (*p == 'l' || *p == 'h' || *p == 'z' || *p == 'j' || *p == 't' || *p == 'L') {
            if (*p == 'l') lcount++;
            p++;
        }
        char conv = *p ? *p++ : 0;
        char spec[96];
        char num[512];
        int n;
        switch (conv) {
        case '%':
            emit('%');
            break;
        case 'c':
            emit((char)(unsigned char)take(a));
            break;
        case 's':
            if (lcount) put_wide((const uint16_t *)(uintptr_t)take(a));
            else put_narrow((const char *)(uintptr_t)take(a));
            break;
        case 'S':
            put_wide((const uint16_t *)(uintptr_t)take(a));
            break;
        case 'd':
        case 'i': {
            long long v = (long long)take(a);
            if (lcount == 0) v = (int)v;
            memcpy(spec, prefix, pi);
            strcpy(spec + pi, "lld");
            n = snprintf(num, sizeof(num), spec, v);
            if (n > 0) { num[n] = 0; emits(num); }
            break;
        }
        case 'u':
        case 'o':
        case 'x':
        case 'X': {
            unsigned long long v = (unsigned long long)take(a);
            if (lcount == 0) v = (unsigned int)v;
            memcpy(spec, prefix, pi);
            spec[pi] = 'l'; spec[pi + 1] = 'l'; spec[pi + 2] = conv; spec[pi + 3] = 0;
            n = snprintf(num, sizeof(num), spec, v);
            if (n > 0) { num[n] = 0; emits(num); }
            break;
        }
        case 'p': {
            unsigned long long v = (unsigned long long)take(a);
            n = snprintf(num, sizeof(num), "0x%llx", v);
            if (n > 0) { num[n] = 0; emits(num); }
            break;
        }
        case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A': {
            uint64_t bits = take(a);
            double d;
            memcpy(&d, &bits, 8);
            memcpy(spec, prefix, pi);
            spec[pi] = conv; spec[pi + 1] = 0;
            n = snprintf(num, sizeof(num), spec, d);
            if (n > 0) { num[n] = 0; emits(num); }
            break;
        }
        default:
            emit('%');
            if (conv) emit(conv);
            break;
        }
    }
}

static void format_wide(const uint16_t *wfmt, Args *a) {
    // Convert the (ASCII) wide format to narrow and reuse the formatter.
    char fmt[1024];
    size_t i = 0;
    if (wfmt) {
        while (wfmt[i] && i + 1 < sizeof(fmt)) { fmt[i] = (char)(wfmt[i] & 0x7f); i++; }
    }
    fmt[i] = 0;
    format_narrow(fmt, a);
}

static int copy_narrow(char *dst, size_t cap, size_t maxcount) {
    size_t limit = cap ? cap - 1 : 0;
    if (maxcount && limit > maxcount - 1) limit = maxcount - 1;
    if (!dst || cap == 0) return (int)g_len;
    size_t n = g_len < limit ? g_len : limit;
    memcpy(dst, g_buf, n);
    dst[n] = 0;
    return (int)n;
}

static int copy_wide(uint16_t *dst, size_t cap, size_t maxcount) {
    size_t limit = cap ? cap - 1 : 0;
    if (maxcount && limit > maxcount - 1) limit = maxcount - 1;
    if (!dst || cap == 0) return (int)g_len;
    size_t n = g_len < limit ? g_len : limit;
    for (size_t i = 0; i < n; i++) dst[i] = (uint16_t)(unsigned char)g_buf[i];
    dst[n] = 0;
    return (int)n;
}

MS int __stdio_common_vsprintf(uint64_t options, char *buf, size_t count,
                               const char *fmt, void *locale, char *args) {
    (void)options; (void)locale;
    g_len = 0;
    Args a = { args };
    format_narrow(fmt, &a);
    return copy_narrow(buf, count, 0);
}

MS int __stdio_common_vsprintf_s(uint64_t options, char *buf, size_t count,
                                 const char *fmt, void *locale, char *args) {
    return __stdio_common_vsprintf(options, buf, count, fmt, locale, args);
}

MS int __stdio_common_vsnprintf_s(uint64_t options, char *buf, size_t count,
                                  size_t maxcount, const char *fmt, void *locale,
                                  char *args) {
    (void)options; (void)locale;
    g_len = 0;
    Args a = { args };
    format_narrow(fmt, &a);
    return copy_narrow(buf, count, maxcount);
}

MS int __stdio_common_vswprintf(uint64_t options, uint16_t *buf, size_t count,
                                const uint16_t *fmt, void *locale, char *args) {
    (void)options; (void)locale;
    g_len = 0;
    Args a = { args };
    format_wide(fmt, &a);
    return copy_wide(buf, count, 0);
}

MS int __stdio_common_vswprintf_s(uint64_t options, uint16_t *buf, size_t count,
                                  const uint16_t *fmt, void *locale, char *args) {
    return __stdio_common_vswprintf(options, buf, count, fmt, locale, args);
}

MS int __stdio_common_vfprintf(uint64_t options, void *stream, const char *fmt,
                               void *locale, char *args) {
    (void)options; (void)locale;
    g_len = 0;
    Args a = { args };
    format_narrow(fmt, &a);
    int fd = stream ? *(int *)stream : 1;
    if (g_len) (void)!write(fd, g_buf, g_len);
    return (int)g_len;
}

MS int __stdio_common_vfwprintf(uint64_t options, void *stream, const uint16_t *fmt,
                                void *locale, char *args) {
    (void)options; (void)locale;
    g_len = 0;
    Args a = { args };
    format_wide(fmt, &a);
    int fd = stream ? *(int *)stream : 1;
    if (g_len) (void)!write(fd, g_buf, g_len);
    return (int)g_len;
}

// zlib inflate for DirectStorage ZLIB requests.
int vi_inflate(uint8_t *dst, size_t cap, const uint8_t *src, size_t len) {
    z_stream s;
    memset(&s, 0, sizeof(s));
    if (inflateInit(&s) != Z_OK) return -1;
    s.next_in = (Bytef *)src;
    s.avail_in = (uInt)len;
    s.next_out = dst;
    s.avail_out = (uInt)cap;
    int r = inflate(&s, Z_FINISH);
    int produced = (int)(cap - s.avail_out);
    inflateEnd(&s);
    return (r == Z_STREAM_END || r == Z_OK) ? produced : -1;
}

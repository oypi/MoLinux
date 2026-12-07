/* Guile 1.6 `gh_*` compatibility layer over Guile 3.0 `<libguile.h>` for Dr. Geo 1.1.0 (amd64 port). */
#ifndef MOLINUX_GUILE_GH_COMPAT_H
#define MOLINUX_GUILE_GH_COMPAT_H

#include <libguile.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

#ifdef __cplusplus
extern "C" {
#endif

static void (*molinux_gh_main_cb)(int, char **) = NULL;

static void molinux_gh_boot_trampoline(void *closure, int argc, char **argv) {
    (void)closure;
    if (molinux_gh_main_cb) {
        molinux_gh_main_cb(argc, argv);
    }
}

static inline void gh_enter(int argc, char **argv, void (*main_prog)(int, char **)) {
    molinux_gh_main_cb = main_prog;
    scm_boot_guile(argc, argv, molinux_gh_boot_trampoline, NULL);
}

static inline SCM gh_load(const char *filename) {
    return scm_c_primitive_load(filename);
}

static inline SCM gh_eval_str(const char *code) {
    return scm_c_eval_string(code);
}

static SCM molinux_eval_str_body(void *data) {
    return scm_c_eval_string((const char *)data);
}

static SCM molinux_eval_file_body(void *data) {
    return scm_c_primitive_load((const char *)data);
}

static inline SCM gh_eval_str_with_catch(const char *code, scm_t_catch_handler handler) {
    return scm_c_catch(SCM_BOOL_T, molinux_eval_str_body, (void *)code,
                       handler, NULL, NULL, NULL);
}

static inline SCM gh_eval_file_with_catch(const char *filename, scm_t_catch_handler handler) {
    return scm_c_catch(SCM_BOOL_T, molinux_eval_file_body, (void *)filename,
                       handler, NULL, NULL, NULL);
}

static inline void gh_new_procedure(const char *proc_name, SCM (*fn)(void),
                                    int n_required, int n_optional, int varp) {
    scm_c_define_gsubr(proc_name, n_required, n_optional, varp, (scm_t_subr)fn);
}

static inline int gh_null_p(SCM x) { return scm_is_true(scm_null_p(x)); }
static inline int gh_number_p(SCM x) { return scm_is_true(scm_number_p(x)); }
static inline int gh_real_p(SCM x) { return scm_is_true(scm_real_p(x)); }
static inline int gh_string_p(SCM x) { return scm_is_string(x); }

static inline SCM gh_car(SCM x) { return scm_car(x); }
static inline SCM gh_cdr(SCM x) { return scm_cdr(x); }
static inline SCM gh_cadr(SCM x) { return scm_cadr(x); }

static inline double gh_scm2double(SCM x) { return scm_to_double(x); }
static inline int gh_scm2int(SCM x) { return scm_to_int(x); }
static inline unsigned long gh_scm2ulong(SCM x) { return scm_to_ulong(x); }
static inline SCM gh_double2scm(double d) { return scm_from_double(d); }
static inline SCM gh_ulong2scm(unsigned long u) { return scm_from_ulong(u); }

static inline char *molinux_scm_chars(SCM x) {
    if (scm_is_string(x)) return scm_to_locale_string(x);
    if (scm_is_symbol(x)) return scm_to_locale_string(scm_symbol_to_string(x));
    return scm_to_locale_string(scm_simple_format(SCM_BOOL_F, scm_from_locale_string("~A"), scm_list_1(x)));
}
#ifndef SCM_CHARS
#define SCM_CHARS(x) molinux_scm_chars(x)
#endif

static inline char *gh_scm2newstr(SCM s, size_t *lenp) {
    char *res = scm_to_locale_string(s);
    if (lenp) {
        *lenp = res ? strlen(res) : 0;
    }
    return res;
}

static inline double *gh_scm2doubles(SCM vector, double *out) {
    size_t len = 0;
    if (scm_is_vector(vector)) {
        len = scm_c_vector_length(vector);
        if (!out) out = (double *)malloc(len * sizeof(double));
        for (size_t i = 0; i < len; ++i) {
            out[i] = scm_to_double(scm_c_vector_ref(vector, i));
        }
    } else if (scm_is_pair(vector)) {
        len = scm_to_size_t(scm_length(vector));
        if (!out) out = (double *)malloc(len * sizeof(double));
        SCM cur = vector;
        for (size_t i = 0; i < len; ++i) {
            out[i] = scm_to_double(scm_car(cur));
            cur = scm_cdr(cur);
        }
    }
    return out;
}

static inline SCM gh_list(SCM first, ...) {
    if (scm_is_eq(first, SCM_UNDEFINED)) return SCM_EOL;
    SCM head = scm_cons(first, SCM_EOL);
    SCM tail = head;
    va_list ap;
    va_start(ap, first);
    for (;;) {
        SCM next = va_arg(ap, SCM);
        if (scm_is_eq(next, SCM_UNDEFINED)) break;
        SCM node = scm_cons(next, SCM_EOL);
        scm_set_cdr_x(tail, node);
        tail = node;
    }
    va_end(ap);
    return head;
}

#ifdef __cplusplus
}
#endif

#endif

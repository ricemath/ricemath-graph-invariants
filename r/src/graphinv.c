/* .Call wrappers for the C library of capi/. Written from capi/include/ricemath_graphinv.h only. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_graphinv.h"

typedef enum {
  K_G_SZ, K_G_U64, K_G_U128, K_G_POLY, K_G_TUTTE, K_G_I32, K_G_U32, K_G_GRAPH,
  K_GK_U128, K_GV_SZ, K_SPEC, K_SPEC32, K_MATCH,
  K_N_U128, K_N_GRAPH, K_AB_GRAPH, K_PETERSEN, K_EDGES
} kind_t;

typedef struct {
  const char *name;
  kind_t kind;
  void *fn;
} entry_t;

#define STR_(x) #x
#define STR(x) STR_(x)
#define PREFIX_LEN 12 /* length of "rm_graphinv_" */
#define P(f) rm_graphinv_##f
#define E(k, f) { STR(P(f)) + PREFIX_LEN, k, (void *)(P(f)) }
#define E2(k, f) E(k, f), E(k, f##_f32)

static const entry_t TABLE[] = {
  E(K_PETERSEN, graph_petersen),
  E(K_N_GRAPH, graph_empty), E(K_N_GRAPH, graph_path), E(K_N_GRAPH, graph_cycle),
  E(K_N_GRAPH, graph_complete), E(K_N_GRAPH, graph_star), E(K_N_GRAPH, graph_wheel),
  E(K_N_GRAPH, graph_hypercube),
  E(K_AB_GRAPH, graph_complete_bipartite), E(K_AB_GRAPH, graph_grid),
  E(K_EDGES, graph_from_edges),
  E(K_SPEC, adjacency_spectrum), E(K_SPEC32, adjacency_spectrum_f32),
  E(K_SPEC, laplacian_spectrum), E(K_SPEC32, laplacian_spectrum_f32),
  E(K_SPEC, signless_laplacian_spectrum), E(K_SPEC32, signless_laplacian_spectrum_f32),
  E(K_SPEC, normalized_laplacian_spectrum), E(K_SPEC32, normalized_laplacian_spectrum_f32),
  E(K_G_POLY, characteristic_polynomial), E(K_G_POLY, laplacian_characteristic_polynomial),
  E(K_G_POLY, chromatic_polynomial), E(K_G_POLY, matching_polynomial),
  E(K_G_POLY, independence_polynomial), E(K_G_POLY, clique_polynomial),
  E(K_G_TUTTE, tutte_polynomial),
  E(K_G_SZ, chromatic_number), E(K_G_SZ, independence_number), E(K_G_SZ, clique_number),
  E(K_G_SZ, component_count), E(K_G_SZ, diameter), E(K_G_SZ, radius), E(K_G_SZ, girth),
  E(K_G_U64, triangle_count), E(K_G_U64, wiener_index),
  E(K_G_U128, perfect_matching_count), E(K_G_U128, spanning_tree_count),
  E(K_N_U128, labeled_graph_count), E(K_N_U128, connected_labeled_graph_count),
  E(K_N_U128, labeled_tree_count), E(K_N_U128, unlabeled_graph_count),
  E(K_N_U128, unlabeled_tree_count),
  E(K_G_POLY, signless_laplacian_characteristic_polynomial),
  E(K_G_POLY, distance_characteristic_polynomial), E(K_G_POLY, seidel_characteristic_polynomial),
  E2(K_G_GRAPH, line_graph),
  E2(K_G_SZ, chromatic_index), E2(K_G_U128, acyclic_orientation_count),
  E2(K_N_U128, labeled_rooted_tree_count), E2(K_N_U128, labeled_forest_count),
  E2(K_N_U128, unlabeled_rooted_tree_count), E2(K_N_U128, unlabeled_connected_graph_count),
  E2(K_N_U128, unlabeled_forest_count), E2(K_N_U128, labeled_even_graph_count),
  E2(K_N_U128, labeled_bicoloured_graph_count),
  E2(K_G_POLY, domination_polynomial), E2(K_G_SZ, domination_number),
  E2(K_G_SZ, independent_domination_number), E2(K_G_SZ, vertex_cover_number),
  E2(K_G_SZ, matching_number), E2(K_G_U128, hosoya_index), E2(K_G_SZ, edge_cover_number),
  E2(K_G_U32, center), E2(K_G_U32, periphery), E2(K_G_I32, is_bipartite),
  E2(K_G_SZ, odd_girth), E2(K_G_U64, hyper_wiener_index), E2(K_G_U64, degree_distance),
  E2(K_G_U64, gutman_index), E2(K_G_POLY, flow_polynomial), E2(K_G_POLY, reliability_polynomial),
  E2(K_GV_SZ, eccentricity), E2(K_MATCH, maximum_matching),
  E2(K_GK_U128, proper_colouring_count),
  E(K_GK_U128, walk_count), E(K_GK_U128, closed_walk_count),
};
#define NTABLE (sizeof TABLE / sizeof TABLE[0])

/* Decimal text of an unsigned 128-bit value (long division by 10 in 32-bit digits). */
static void u128_text(uint64_t lo, uint64_t hi, char *buf)
{
  uint32_t w[4] = {(uint32_t)lo, (uint32_t)(lo >> 32), (uint32_t)hi, (uint32_t)(hi >> 32)};
  char tmp[48];
  int n = 0;
  while (w[0] | w[1] | w[2] | w[3]) {
    uint64_t rem = 0;
    for (int i = 3; i >= 0; i--) {
      uint64_t cur = (rem << 32) | w[i];
      w[i] = (uint32_t)(cur / 10);
      rem = cur % 10;
    }
    tmp[n++] = (char)('0' + rem);
  }
  if (n == 0) tmp[n++] = '0';
  for (int i = 0; i < n; i++) buf[i] = tmp[n - 1 - i];
  buf[n] = 0;
}

static void i128_text(uint64_t lo, int64_t hi, char *buf)
{
  if (hi < 0) {
    uint64_t nlo = ~lo + 1;
    uint64_t nhi = ~(uint64_t)hi + (nlo == 0 ? 1 : 0);
    buf[0] = '-';
    u128_text(nlo, nhi, buf + 1);
  } else {
    u128_text(lo, (uint64_t)hi, buf);
  }
}

/* A graph in R is a double vector: n, then the 32 adjacency rows. */
static SEXP graph_to_r(const rm_graphinv_graph *g)
{
  SEXP v = PROTECT(Rf_allocVector(REALSXP, 33));
  REAL(v)[0] = (double)g->n;
  for (int i = 0; i < 32; i++) REAL(v)[i + 1] = (double)g->adjacency[i];
  UNPROTECT(1);
  return v;
}

static int graph_from_r(SEXP s, rm_graphinv_graph *g)
{
  if (TYPEOF(s) != REALSXP || XLENGTH(s) != 33) return 0;
  double n = REAL(s)[0];
  if (!(n >= 0 && n <= 4294967295.0)) return 0;
  g->n = (uint32_t)n;
  for (int i = 0; i < 32; i++) {
    double a = REAL(s)[i + 1];
    if (!(a >= 0 && a <= 4294967295.0)) return 0;
    g->adjacency[i] = (uint32_t)a;
  }
  return 1;
}

/* Reads a whole-number argument; a bad value sets *ok to 0. */
static size_t arg_size(SEXP args, R_xlen_t i, int *ok)
{
  if (TYPEOF(args) != REALSXP || i >= XLENGTH(args)) { *ok = 0; return 0; }
  double d = REAL(args)[i];
  if (!(d >= 0 && d < 9007199254740992.0) || d != (double)(uint64_t)d) { *ok = 0; return 0; }
  return (size_t)d;
}

static SEXP poly_r(const rm_graphinv_poly *p)
{
  uint32_t deg = p->degree < RM_GRAPHINV_POLY_LEN ? p->degree : RM_GRAPHINV_POLY_LEN - 1;
  SEXP v = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)deg + 1));
  char buf[64];
  for (uint32_t i = 0; i <= deg; i++) {
    i128_text(p->coefficients[i].lo, p->coefficients[i].hi, buf);
    SET_STRING_ELT(v, i, Rf_mkChar(buf));
  }
  UNPROTECT(1);
  return v;
}

static SEXP error_r(const rm_graphinv_error_detail *d, int32_t status)
{
  const char *names[] = {"kind", "kind_name", "field", "reason", ""};
  SEXP r = PROTECT(Rf_mkNamed(VECSXP, names));
  char field[33], reason[129];
  memcpy(field, d->field, 32);
  field[32] = 0;
  memcpy(reason, d->reason, 128);
  reason[128] = 0;
  SET_VECTOR_ELT(r, 0, Rf_ScalarInteger(rm_graphinv_error_kind(status)));
  SET_VECTOR_ELT(r, 1, Rf_mkString(rm_graphinv_error_kind_name(status)));
  SET_VECTOR_ELT(r, 2, Rf_mkString(field));
  SET_VECTOR_ELT(r, 3, Rf_mkString(reason));
  UNPROTECT(1);
  return r;
}

static SEXP result(int32_t status, SEXP value, const rm_graphinv_error_detail *d)
{
  const char *names[] = {"status", "value", "error", ""};
  SEXP r = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(r, 0, Rf_ScalarInteger(status));
  if (status == 0) SET_VECTOR_ELT(r, 1, value);
  else SET_VECTOR_ELT(r, 2, error_r(d, status));
  UNPROTECT(1);
  return r;
}

typedef rm_graphinv_error_detail det_t;
typedef rm_graphinv_graph gr_t;
typedef int32_t (*f_g_sz)(const gr_t *, size_t *, det_t *);
typedef int32_t (*f_g_u64)(const gr_t *, uint64_t *, det_t *);
typedef int32_t (*f_g_u128)(const gr_t *, rm_graphinv_u128 *, det_t *);
typedef int32_t (*f_g_poly)(const gr_t *, rm_graphinv_poly *, det_t *);
typedef int32_t (*f_g_tutte)(const gr_t *, rm_graphinv_tutte *, det_t *);
typedef int32_t (*f_g_i32)(const gr_t *, int32_t *, det_t *);
typedef int32_t (*f_g_u32)(const gr_t *, uint32_t *, det_t *);
typedef int32_t (*f_g_graph)(const gr_t *, gr_t *, det_t *);
typedef int32_t (*f_n_u128)(size_t, rm_graphinv_u128 *, det_t *);
typedef int32_t (*f_n_graph)(size_t, gr_t *, det_t *);
typedef int32_t (*f_ab_graph)(size_t, size_t, gr_t *, det_t *);
typedef int32_t (*f_petersen)(gr_t *, det_t *);
typedef int32_t (*f_edges)(size_t, const size_t *, size_t, gr_t *, det_t *);
typedef int32_t (*f_gk_u128)(const gr_t *, uint32_t, rm_graphinv_u128 *, det_t *);
typedef int32_t (*f_gv_sz)(const gr_t *, size_t, size_t *, det_t *);
typedef int32_t (*f_spec)(const gr_t *, double *, size_t, size_t *, det_t *);
typedef int32_t (*f_spec32)(const gr_t *, float *, size_t, size_t *, det_t *);
typedef int32_t (*f_match)(const gr_t *, size_t *, size_t, size_t *, det_t *);

#define BAD(pos) (RM_GRAPHINV_INVALID_INPUT + 256 * (pos))

static SEXP u128_r(const rm_graphinv_u128 *o)
{
  char b[48];
  u128_text(o->lo, o->hi, b);
  return Rf_mkString(b);
}

/* Runs one entry; returns the status and sets *val (already protected by the caller's slot). */
static int32_t run(const entry_t *e, const gr_t *g, SEXP args, det_t *d, SEXP *val)
{
  int ok = 1;
  int32_t st;
  switch (e->kind) {
  case K_G_SZ: {
    size_t o = 0;
    st = ((f_g_sz)e->fn)(g, &o, d);
    if (st == 0) *val = Rf_ScalarReal((double)o);
    return st; }
  case K_G_U64: {
    uint64_t o = 0;
    char b[48];
    st = ((f_g_u64)e->fn)(g, &o, d);
    if (st == 0) { u128_text(o, 0, b); *val = Rf_mkString(b); }
    return st; }
  case K_G_U128: {
    rm_graphinv_u128 o = {0, 0};
    st = ((f_g_u128)e->fn)(g, &o, d);
    if (st == 0) *val = u128_r(&o);
    return st; }
  case K_G_POLY: {
    rm_graphinv_poly o;
    memset(&o, 0, sizeof o);
    st = ((f_g_poly)e->fn)(g, &o, d);
    if (st == 0) *val = poly_r(&o);
    return st; }
  case K_G_TUTTE: {
    static rm_graphinv_tutte o;
    memset(&o, 0, sizeof o);
    st = ((f_g_tutte)e->fn)(g, &o, d);
    if (st == 0) {
      uint32_t xd = o.x_degree < RM_GRAPHINV_TUTTE_LEN ? o.x_degree : RM_GRAPHINV_TUTTE_LEN - 1;
      uint32_t yd = o.y_degree < RM_GRAPHINV_TUTTE_LEN ? o.y_degree : RM_GRAPHINV_TUTTE_LEN - 1;
      SEXP v = PROTECT(Rf_allocVector(STRSXP, 2 + (R_xlen_t)(xd + 1) * (yd + 1)));
      char b[48];
      snprintf(b, sizeof b, "%u", xd);
      SET_STRING_ELT(v, 0, Rf_mkChar(b));
      snprintf(b, sizeof b, "%u", yd);
      SET_STRING_ELT(v, 1, Rf_mkChar(b));
      R_xlen_t k = 2;
      for (uint32_t i = 0; i <= xd; i++)
        for (uint32_t j = 0; j <= yd; j++) {
          u128_text(o.coefficients[i * RM_GRAPHINV_TUTTE_LEN + j], 0, b);
          SET_STRING_ELT(v, k++, Rf_mkChar(b));
        }
      UNPROTECT(1);
      *val = v;
    }
    return st; }
  case K_G_I32: {
    int32_t o = 0;
    st = ((f_g_i32)e->fn)(g, &o, d);
    if (st == 0) *val = Rf_ScalarLogical(o != 0);
    return st; }
  case K_G_U32: {
    uint32_t o = 0;
    st = ((f_g_u32)e->fn)(g, &o, d);
    if (st == 0) *val = Rf_ScalarReal((double)o);
    return st; }
  case K_G_GRAPH: {
    gr_t o;
    memset(&o, 0, sizeof o);
    st = ((f_g_graph)e->fn)(g, &o, d);
    if (st == 0) *val = graph_to_r(&o);
    return st; }
  case K_N_U128: {
    size_t n = arg_size(args, 0, &ok);
    rm_graphinv_u128 o = {0, 0};
    if (!ok) return BAD(0);
    st = ((f_n_u128)e->fn)(n, &o, d);
    if (st == 0) *val = u128_r(&o);
    return st; }
  case K_N_GRAPH: {
    size_t n = arg_size(args, 0, &ok);
    gr_t o;
    memset(&o, 0, sizeof o);
    if (!ok) return BAD(1);
    st = ((f_n_graph)e->fn)(n, &o, d);
    if (st == 0) *val = graph_to_r(&o);
    return st; }
  case K_AB_GRAPH: {
    size_t a = arg_size(args, 0, &ok);
    size_t b = arg_size(args, 1, &ok);
    gr_t o;
    memset(&o, 0, sizeof o);
    if (!ok) return BAD(1);
    st = ((f_ab_graph)e->fn)(a, b, &o, d);
    if (st == 0) *val = graph_to_r(&o);
    return st; }
  case K_PETERSEN: {
    gr_t o;
    memset(&o, 0, sizeof o);
    st = ((f_petersen)e->fn)(&o, d);
    if (st == 0) *val = graph_to_r(&o);
    return st; }
  case K_EDGES: {
    /* args: n, then the endpoints u0, v0, u1, v1, ... */
    size_t n = arg_size(args, 0, &ok);
    R_xlen_t m = (TYPEOF(args) == REALSXP) ? XLENGTH(args) - 1 : -1;
    if (!ok || m < 0 || m % 2 != 0) return BAD(2);
    size_t *edges = (size_t *)R_alloc((size_t)m + 1, sizeof(size_t));
    for (R_xlen_t i = 0; i < m && ok; i++) edges[i] = arg_size(args, i + 1, &ok);
    gr_t o;
    memset(&o, 0, sizeof o);
    if (!ok) return BAD(2);
    st = ((f_edges)e->fn)(n, edges, (size_t)(m / 2), &o, d);
    if (st == 0) *val = graph_to_r(&o);
    return st; }
  case K_GK_U128: {
    size_t k = arg_size(args, 0, &ok);
    rm_graphinv_u128 o = {0, 0};
    if (!ok || k > 4294967295u) return BAD(2);
    st = ((f_gk_u128)e->fn)(g, (uint32_t)k, &o, d);
    if (st == 0) *val = u128_r(&o);
    return st; }
  case K_GV_SZ: {
    size_t v = arg_size(args, 0, &ok);
    size_t o = 0;
    if (!ok) return BAD(2);
    st = ((f_gv_sz)e->fn)(g, v, &o, d);
    if (st == 0) *val = Rf_ScalarReal((double)o);
    return st; }
  case K_SPEC:
  case K_SPEC32: {
    size_t cap = arg_size(args, 0, &ok);
    size_t cnt = 0;
    if (!ok || cap > 1024) return BAD(2);
    double *buf = (double *)R_alloc(cap + 1, sizeof(double));
    float *buf32 = (float *)R_alloc(cap + 1, sizeof(float));
    st = e->kind == K_SPEC ? ((f_spec)e->fn)(g, buf, cap, &cnt, d)
                           : ((f_spec32)e->fn)(g, buf32, cap, &cnt, d);
    if (st == 0) {
      if (cnt > cap) cnt = cap;
      SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)cnt));
      for (size_t i = 0; i < cnt; i++) REAL(v)[i] = e->kind == K_SPEC ? buf[i] : (double)buf32[i];
      UNPROTECT(1);
      *val = v;
    }
    return st; }
  case K_MATCH: {
    size_t cap = arg_size(args, 0, &ok);
    size_t cnt = 0;
    if (!ok || cap > 1024) return BAD(2);
    size_t *buf = (size_t *)R_alloc(2 * cap + 2, sizeof(size_t));
    st = ((f_match)e->fn)(g, buf, cap, &cnt, d);
    if (st == 0) {
      if (cnt > cap) cnt = cap;
      SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(2 * cnt)));
      for (size_t i = 0; i < 2 * cnt; i++) REAL(v)[i] = (double)buf[i];
      UNPROTECT(1);
      *val = v;
    }
    return st; }
  }
  return RM_GRAPHINV_UNKNOWN_ERROR;
}

/* .Call(name, graph, args): graph is NULL or a graph vector; args is a double vector of whole numbers.
 * Returns list(status, value) or list(status, error); a library error never stops R. */
SEXP gi_call(SEXP name, SEXP graph, SEXP args)
{
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  const char *nm = CHAR(STRING_ELT(name, 0));
  const entry_t *e = NULL;
  for (size_t i = 0; i < NTABLE; i++)
    if (strcmp(TABLE[i].name, nm) == 0) { e = &TABLE[i]; break; }
  if (e == NULL) Rf_error("unknown function: %s", nm);

  det_t d;
  memset(&d, 0, sizeof d);
  gr_t g;
  memset(&g, 0, sizeof g);
  if (e->kind <= K_MATCH && !graph_from_r(graph, &g))
    Rf_error("graph must be a graph vector made by this package");
  SEXP val = R_NilValue;
  PROTECT_INDEX pi;
  PROTECT_WITH_INDEX(val, &pi);
  SEXP out = R_NilValue;
  int32_t st = run(e, &g, args, &d, &out);
  REPROTECT(val = out, pi);
  SEXP r = result(st, val, &d);
  UNPROTECT(1);
  return r;
}

SEXP gi_names(void)
{
  SEXP v = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)NTABLE));
  for (size_t i = 0; i < NTABLE; i++) SET_STRING_ELT(v, (R_xlen_t)i, Rf_mkChar(TABLE[i].name));
  UNPROTECT(1);
  return v;
}

SEXP gi_version(void) { return Rf_mkString(rm_graphinv_version()); }

static const R_CallMethodDef CALLS[] = {
  {"gi_call", (DL_FUNC)&gi_call, 3},
  {"gi_names", (DL_FUNC)&gi_names, 0},
  {"gi_version", (DL_FUNC)&gi_version, 0},
  {NULL, NULL, 0}
};

void R_init_graphinv(DllInfo *dll)
{
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}

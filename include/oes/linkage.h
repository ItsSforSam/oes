#ifndef _OES_LINKAGE_H
#define _OES_LINKAGE_H
// This should be the default, but sometimes
// GCC and Clang like to apply C++ rules and mangle, which
// is usually fine per-transition unit
// but we may want to ensure
#ifdef __cplusplus
#define NO_MANGLE extern "C"
#else
#define NO_MANGLE
#endif


#endif /* _OES_LINKAGE_H*/

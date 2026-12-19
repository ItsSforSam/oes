#ifndef _UAPI_OES_TYPES_H
#define  _UAPI_OES_TYPES_H
// @NOTE: Any types defined here are dependent on your OS, architecture and libc
//        something may be defined as unsigned short on one and on another can be a signed long long
//        Don't assume the underlying type folks        

#ifndef __ASSEMBLY__
/*
 * __xx is ok: it doesn't pollute the POSIX namespace. Use these in the
 * header files exported to user space
 */

typedef __signed__ char __s8;
typedef unsigned char __u8;

typedef __signed__ short __s16;
typedef unsigned short __u16;

typedef __signed__ int __s32;
typedef unsigned int __u32;

#ifdef __GNUC__
__extension__ typedef __signed__ long long __s64;
__extension__ typedef unsigned long long __u64;
#else
typedef __signed__ long long __s64;
typedef unsigned long long __u64;
#endif

#endif /* !__ASSEMBLY__ */

typedef unsigned int mode_t;

typedef unsigned int uid_t;
typedef unsigned int pid_t;
typedef unsigned int gid_t;
typedef unsigned long dev_t;
typedef unsigned long ino_t;

#endif /*!_UAPI_OES_TYPES_H*/

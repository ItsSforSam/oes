#ifndef _ARCH_X86_LINKAGE_H
#define _ARCH_X86_LINKAGE_H
#include <oes/linkage.h>

#define asmlinkage NO_MANGLE __attribute__((regparm(0)))


#endif /* !_ARCH_X86_LINKAGE_H*/

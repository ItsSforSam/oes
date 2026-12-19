#ifndef _OES_PRINTK_H
#define _OES_PRINTK_H

#include <arch/x86_64/linkage.h> // @TODO: just have it be <arch/linkage.h>

asmlinkage int printk(char level, const char *restrict f, ...);

#endif /*!_OES_PRINTK_H*/

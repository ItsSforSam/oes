#ifndef _UAPI_SYS_STAT_H
#define _UAPI_SYS_STAT_H

// @TODO: Use our own defs

#define S_ISUID     04000   // set-user-ID bit (see execve(2))
#define S_ISGID     02000   //set-group-ID bit
#define S_ISVTX     01000   // sticky bit

#define S_IRWXU     00700   // owner has read, write, and execute
                            // permission
#define S_IRUSR    00400    // owner has read permission
#define S_IWUSR     00200   //owner has write permission
#define S_IXUSR     00100   // owner has execute permission

#define S_IRWXG     00070 //  group has read, write, and execute
                          // permission
#define S_IRGRP     00040   // group has read permission
#define S_IWGRP     00020   // group has write permission
#define S_IXGRP     00010   // group has execute permission

#define S_IRWXO     00007  // others (not in group) have read, write,
                    // and execute permission
#define S_IROTH     00004  // others have read permission
#define S_IWOTH     00002  // others have write permission
#define S_IXOTH     00001  // others have execute permission


#endif /* _UAPI_SYS_STAT_H */

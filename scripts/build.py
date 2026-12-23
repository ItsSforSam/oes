#!/bin/env python3
"""
This builds a image
"""
import os

import typing as t
from pathlib import Path
import argparse
__all__ = ["SRCTREE","FINAL_BIN","CompilerFailedError","TargetTriple","compile", "make_bin"]



class Arguments(argparse.Namespace):
    target:"TargetTriple"
    path:Path

def eprint(*args,**kwargs):
    import sys
    kwargs.setdefault("file",sys.stderr)
    print(*args,**kwargs)
def _get_env_path(p:str,default:t.Optional[Path]=None)->Path:
    import os
    # we check both return types
    p = os.getenv(p) # pyright: ignore[reportAssignmentType]
    if p is None:
        if default is None:
            raise RuntimeError(f"`{p}` is not defined in environment, are you running this properly?")
        return default

            
    else:
        return Path(p)


SRCTREE: t.Final = _get_env_path("SRCTREE")
FINAL_BIN: t.Final = _get_env_path("FINAL_BIN") # $(SRCTREE)/bin

del _get_env_path # remove it as we don't use it again

class CompilerFailedError(RuntimeError):
    """
    Used with `--build` flag

    The compiler has failed
    """
    ...
class TargetTriple:
    __arch:str
    __is_uefi:bool
    def __init__(self,v:str):
        t= v.split("-")
        if len(t) < 3:
            raise ValueError(f"Malformed Target triple {v!r}")
        self.__arch = t[0]
        self.__is_uefi = True if t[-1] == "uefi" else False
    
    def __repr__(self) -> str:
        v = "uefi" if self.__is_uefi else "none"
        arch = self.__arch
        return "{arch}-unknown-{v}"
    @property    
    def arch(self)->str:
        """
        Architecture of the target triple
        """
        return self.__arch
    @arch.setter
    def arch(self,_):
        raise AttributeError("TargetTriple's arch attribute is immutable")

    @arch.deleter
    def arch(self):
        raise AttributeError("TargetTriple's arch attribute is immutable")
    
    def is_uefi(self)->bool:
        # don't need to use a setter
        return self.__is_uefi 

def compile(triple:"TargetTriple"):
    import subprocess
    # import subprocess
    args = ["cargo", "build"]
    args.append(f"--target={triple}")
    if triple.is_uefi:
        args.append("--features=uefi")
    proc:subprocess.CompletedProcess[bytes]
    try:
        proc = subprocess.run(
        args,
        check=True
        )
    except subprocess.CalledProcessError as e:
        raise CompilerFailedError("RUSTC has failed. Either this is a us bug or rust bug.") from e


def set_up_dirs():
    global SRCTREE, FINAL_BIN
    import subprocess
    import shutil
    print(f"Removing `{FINAL_BIN}`")
    subprocess.run(
        ["rm","-r","--one-file-system","-v",FINAL_BIN],
        cwd=SRCTREE,
        check=True,
        stderr=subprocess.STDOUT,
        stdout=subprocess.STDOUT,
    )
    grub_dir = FINAL_BIN / "boot" / "grub"
    os.makedirs(grub_dir)
    shutil.copy(SRCTREE / "grub.cfg", grub_dir,follow_symlinks=False)

def make_bin(kernel_bin:Path):
    """
    Make a source image

    :param kernel_bin: The kernel binary path 
    """
    global SRCTREE, FINAL_BIN
    set_up_dirs()

    import shutil
    shutil.copy(kernel_bin, FINAL_BIN / "boot" /"oes.bin")
    # UEFI firmware
    try:
        shutil.copyfile("/usr/share/OVMF/OVMF_CODE.fd",FINAL_BIN, follow_symlinks=False)
        shutil.copyfile("/usr/share/OVMF/OVMF_VARS.fd",FINAL_BIN, follow_symlinks=False)
    except FileNotFoundError:
        eprint("OVMF uefi firmware not found, errors may occur")
    import subprocess
    subprocess.run(
        ["grub-mkrescue", "-o", FINAL_BIN / "oes.ios", ]
    )
    
def _get_parser()->"argparse.ArgumentParser":
    import argparse
    parser = argparse.ArgumentParser()
    parser.suggest_on_error = True # If available, enable
    parser.add_argument(
            *[
            "--target"
            ],
            help="The target triple",
            metavar="TARGET-TRIPLE",
            type=TargetTriple,
            required=True,
            default=TargetTriple("x86_64-unknown-none")
        )
    parser.add_argument(
            "--path",
            help="The path of the compiled binary",
            type=Path,
        )

    return parser

def main(argv:t.Optional[list[str]]=None):
    parser = _get_parser()
    args = parser.parse_args(argv,Arguments)
    make_bin(args.path)


if __name__ == "__main__":
    main()

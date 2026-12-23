#!/bin/env python3
from __future__ import annotations
import argparse
import typing as t
from pathlib import Path
import subprocess
import contextlib
import shutil
import os
from build import *
# bin = Path("./bin")
def main():

    p = _get_parser()
    args = p.parse_args()

    if args.build:
        compile(args.target)
    


def _get_parser()->argparse.ArgumentParser:
    parser = argparse.ArgumentParser()
    parser.suggest_on_error = True # If available, enable
    exclusive = parser.add_mutually_exclusive_group()
    exclusive.add_argument(
            "--path",
        help="The path of the compiled binary",
        type=Path,
        # required=True,
# metavar="triple",
    )
    exclusive.add_argument(
        *[
            "--build",
        ],
        help="Have this program auto build",
        action="store_true",
        default=False,
    )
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
    

    return parser



def image(kernel_bin:Path):
    """
    This will create a boot image
    """
    
    


    dfile = FINAL_BIN / "disk.dd"
    subprocess.run( # create an empty disk image file, 128 megabytes in size. 
        ["dd","if=/dev/zero",f"of={dfile}", "bs=1048576", "count=128"],
        check=True
    )
    losetup_cmd = [f"losetup -o {2048*512} --sizelimit {8*1024*1024} --show -f ".split(),f"{dfile}"]
    print("We need you to enter your password to allow loop devices")
    e = subprocess.run(
        losetup_cmd,
    )
    if e.returncode != 0 and b"Permission denied" in e.stderr:
        # We use pkexec instead of sudo due to two things
        # 1. We don't need to interact with passwords
        # 2. We don't need to use `sudo -S`

        e = subprocess.run(
            ["pkexec" "--keep-cwd", *losetup_cmd],
            check=True
        )





if __name__ == "__main__":
    main()

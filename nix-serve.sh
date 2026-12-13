#!/usr/bin/env nix-shell
#!nix-shell -i bash -p pkg-config openssh

addr="127.0.0.1"
while getopts ":lh" opt; do
    case "$opt" in
	h)
	    echo "Usage: $0 [-h | -l] "
	    exit 0
	    ;;
	l) addr="0.0.0.0" ;;
    esac
done

cd ./site
dx serve --addr="$addr"

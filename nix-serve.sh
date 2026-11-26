#!/usr/bin/env nix-shell
#!nix-shell -i bash -p pkg-config openssh

cd ./site
dx serve

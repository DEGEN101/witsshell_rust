#! /bin/bash

if ! [[ -x target/debug/witsshell_rust ]]; then
    echo "wish executable does not exist"
    exit 1
fi

tester/run-tests.sh -c

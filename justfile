
default:
    @just --list

[doc('Delete all Scratch contents and recreate empty Agent_Tasks, Audit, Design, and Screenshots folders.')]
scratch-clean:
    bash Code/Just/Scripts/clean_Scratch.sh

[doc('Show the compressor build on javPc and the one installed on g12: version, checksum, time, and whether they match.')]
g12-status:
    bash Code/Just/Scripts/g12_Binary.sh status

[doc('Build and test the committed code on javPc, install it atomically as /usr/local/bin/compressor on g12, and verify it. Only when the user asks.')]
g12-install:
    bash Code/Just/Scripts/g12_Binary.sh install

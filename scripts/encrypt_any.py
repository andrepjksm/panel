#!/usr/bin/env python3
"""Enkripsi file sembarang -> SP1+nonce12+AES-256-GCM ciphertext. Key sama seperti encrypt_panel.py.
Pakai: python3 scripts/encrypt_any.py inner.dex payload.enc
"""
import os, sys
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

A = bytes([0x53,0x61,0x68,0x70,0x6f,0x65,0x2d,0x32,0x30,0x32,0x36,0x2d,0x50,0x61,0x6e,0x65])
B = bytes([0x6c,0x2d,0x4b,0x65,0x79,0x2d,0x71,0x5a,0x78,0x39,0x2d,0x4d,0x70,0x38,0x77,0x72])

def derive():
    k = bytearray(32)
    for i in range(16):
        k[i] = (A[i] ^ B[i] ^ ((i * 7 + 13) & 0xff))
        k[i + 16] = (B[i] ^ A[(i + 5) % 16] ^ ((255 - i * 3) & 0xff))
    return bytes(k)

def main():
    src, dst = sys.argv[1], sys.argv[2]
    plain = open(src, 'rb').read()
    nonce = os.urandom(12)
    ct = AESGCM(derive()).encrypt(nonce, plain, None)
    os.makedirs(os.path.dirname(dst) or '.', exist_ok=True)
    blob = b'SP1' + nonce + ct
    open(dst, 'wb').write(blob)
    assert AESGCM(derive()).decrypt(blob[3:15], blob[15:], None) == plain
    print(f"enc OK {len(plain)} -> {len(blob)}  {dst}")

if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""Verifikasi APK final: tidak ada index.html polos, tidak ada needle panel di zip.
Pakai: python3 scripts/verify_apk.py PanelSapilada.apk
"""
import sys, zipfile

NEEDLES = [b'PREMIUM REALBASE', b'sapilada-87d51', b'<html', b'loginSecret', b'raw.json']
def main():
    path = sys.argv[1]
    z = zipfile.ZipFile(path)
    names = z.namelist()
    assert 'assets/index.html' not in names, "index.html polos masih ada!"
    assert 'assets/panel.enc' in names, "panel.enc hilang!"
    for n in names:
        data = z.read(n)
        for nd in NEEDLES:
            assert nd not in data, f"needle {nd!r} bocor di {n}"
    print("verify OK:", names)

if __name__ == '__main__':
    main()

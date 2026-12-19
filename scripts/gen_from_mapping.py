#!/usr/bin/env python3
"""Baca R8 mapping -> tulis native/src/gen.rs + manifest launcher hasil obfuscate.

Mapping diformat R8:  "com.sapilada.panel.MainActivity -> a.b.c:"
                     "    java.lang.String n1() -> d:"   (nama baru di kanan)
Pakai: python3 scripts/gen_from_mapping.py mapping.txt native/src/gen.rs app/AndroidManifest.xml
Tidak ada mapping (build lokal tanpa R8) -> identitas.
"""
import re, sys

def parse(path):
    cls_new = "com/sapilada/panel/MainActivity"
    m1 = m2 = None
    txt = open(path).read() if path else ""
    cur = None
    for line in txt.splitlines():
        hm = re.match(r'^(\S+) -> (\S+):\s*$', line)
        if hm:
            cur = hm.group(1)
            if cur == "com.sapilada.panel.MainActivity":
                cls_new = hm.group(2).replace(".", "/")
            continue
        mm = re.match(r'^\s+.*\b(n1|n2)\(.*\) -> (\S+):?\s*$', line)
        if mm and cur == "com.sapilada.panel.MainActivity":
            if mm.group(1) == "n1": m1 = mm.group(2)
            else: m2 = mm.group(2)
    return cls_new, m1 or "n1", m2 or "n2"

def main():
    mapping, gen_out, manifest = sys.argv[1], sys.argv[2], sys.argv[3]
    cls, m1, m2 = parse(mapping if mapping != "-" else None)
    gen = (
        f'pub const CLASS_PATH: &[u8] = b"{cls}\\0";\n'
        f'pub const M_DECRYPT: &[u8] = b"{m1}\\0";\n'
        f'pub const SIG_DECRYPT: &[u8] = b"()Ljava/lang/String;\\0";\n'
        f'pub const M_TRACER: &[u8] = b"{m2}\\0";\n'
        f'pub const SIG_TRACER: &[u8] = b"()I\\0";\n'
    )
    open(gen_out, 'w').write(gen)
    # manifest: ganti nama activity ke hasil R8 (dot form)
    mf = open(manifest).read()
    dotted = cls.replace("/", ".")
    mf2 = re.sub(r'android:name="\.MainActivity"', f'android:name="{dotted}"', mf)
    open(manifest, 'w').write(mf2)
    print(f"gen OK class={cls} n1->{m1} n2->{m2}")

if __name__ == '__main__':
    main()

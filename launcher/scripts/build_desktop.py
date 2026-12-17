# Copyright (C) 2026 the Kelvaroq contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
"""Build the desktop companion with the compiler and WPF assemblies supplied by Windows."""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

def check_shapes(*folders):
    """design/tokens.json says shape.radius 0: no rounded corner in the code of the launcher and OceanBay Setup
    (a CornerRadius, a Rectangle with RadiusX/RadiusY, a rounded rectangle drawn). Boxes are square or cut (Chamfer)."""
    # OceanBay's rounded controls supersede the foundation's square-only rule.
    tokens = Path(__file__).resolve().parents[1] / "design/tokens.json"
    if json.loads(tokens.read_text(encoding="utf-8"))["shape"]["radius"] > 0:
        return
    rounded = re.compile(r"CornerRadius|DrawRoundedRectangle|new\s+Rectangle\s*\{[^}]*Radius[XY]|<Rectangle\b[^>]*Radius[XY]")
    for folder in folders:
        for path in sorted([*folder.glob("*.cs"), *folder.glob("*.xaml")]):
            code = "\n".join("" if line.lstrip().startswith("//") else line for line in path.read_text(encoding="utf-8").splitlines())
            found = rounded.search(code)
            if found:
                line = code.count("\n", 0, found.start()) + 1
                raise SystemExit(f"{path.name}:{line}: a rounded corner ({found.group(0)[:40]}); the design has none (design/tokens.json, shape)")


def check_us_english(*files):
    """The English texts (the values of en.json, ux-en.json, menu-en.json, setup-en.json) are in US spelling: a
    British form (licence, optimise, colour, centre, cancelled, grey…) stops the build. Keys are not read."""
    british = re.compile(r"\b(licences?|colours?|behaviours?|favour\w*|honour\w*|neighbour\w*|centr(?:es?|ed|ing)|metres?|litres?|theatres?"
                         r"|fibres?|cancell(?:ed|ing)|travell(?:ed|ing)|labell(?:ed|ing)|modell(?:ed|ing)|signall(?:ed|ing)|grey(?:ed|s)?"
                         r"|catalogue|dialogue|programme|artefacts?|analys(?:e|ed|es|ing)|[a-z]+is(?:e|ed|es|ing|ation|ations))\b", re.I)
    us_ise = {"advise", "advertise", "anise", "arise", "bruise", "chastise", "comprise", "compromise", "concise", "cruise", "demise",
              "despise", "devise", "disguise", "enterprise", "excise", "exercise", "expertise", "franchise", "guise", "improvise",
              "merchandise", "noise", "paradise", "poise", "praise", "precise", "premise", "promise", "raise", "revise", "rise",
              "supervise", "surmise", "surprise", "televise", "wise", "otherwise", "likewise", "clockwise"}
    def base(word):
        return re.sub(r"(ation|ations|ing|ed|es|e)$", "e", word.lower())
    for path in files:
        def walk(node, key=""):
            if isinstance(node, dict):
                for k, v in node.items():
                    walk(v, k)
            elif isinstance(node, list):
                for v in node:
                    walk(v, key)
            elif isinstance(node, str):
                for found in british.finditer(node):
                    word = found.group(0)
                    if word.lower() in us_ise or base(word) in us_ise:
                        continue
                    raise SystemExit(f"{Path(path).name}: {key}: \"{word}\" is a British spelling; the English texts use US spelling")
        walk(json.loads(Path(path).read_text(encoding="utf-8")))


def check_tokens(tokens, *templates):
    """design/tokens.json parses, and every {{path}} (or {{ms:path}}) of the templates names a value in it."""
    data = json.loads(tokens.read_text(encoding="utf-8"))
    if data.get("format") != "oceanbay-design-tokens":
        raise SystemExit(str(tokens) + ": not a oceanbay-design-tokens file")
    for template in templates:
        for path in sorted(set(re.findall(r"\{\{(?:ms:)?([A-Za-z0-9.]+)\}\}", template.read_text(encoding="utf-8")))):
            node = data
            for part in path.split("."):
                if not isinstance(node, dict) or part not in node:
                    raise SystemExit(template.name + ": {{" + path + "}} is not in design/tokens.json")
                node = node[part]
    return tokens


def check_texts(files):
    """Every text file of the interface parses, every value is a string (the launcher reads each file as a flat table of
    strings and stops at start otherwise), and no value carries a control character but a line break."""
    for path in files:
        for key, value in json.loads(path.read_text(encoding="utf-8")).items():
            if not isinstance(value, str):
                raise SystemExit(f"{path.name}: {key} is not a string")
            if re.search(r"[\x00-\x09\x0b-\x1f]", value):
                raise SystemExit(f"{path.name}: {key} holds a control character")


def csc(framework, rsp, args):
    """Runs the framework's csc.exe with `args` read from the response file `rsp`, one argument a line, quoted as on a
    command line: the launcher's sources and resources make a command line past Windows' limit (WinError 206)."""
    lines = [subprocess.list2cmdline([str(a)]) for a in args]
    text = "\n".join(lines) + "\n"
    rsp.write_bytes(text.encode("ascii") if text.isascii() else text.encode("utf-8-sig"))
    subprocess.run([framework / "csc.exe", "@" + str(rsp)], check=True)


def build(out, version):
    src = Path(__file__).resolve().parents[1] / "src/launcher"
    framework = Path(os.environ["WINDIR"]) / "Microsoft.NET/Framework64/v4.0.30319"
    sdk = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
    compilers = sorted(sdk.glob("10.*/x64/rc.exe"), key=lambda p: tuple(map(int, p.parents[1].name.split("."))))
    rc = shutil.which("rc.exe") or compilers[-1]
    core, _, pre = version.partition("-test.")
    numeric = core + "." + (pre if pre else "0")
    nums = ",".join(numeric.split("."))
    manifest = out / "app.manifest"
    manifest.write_text((src / "app.manifest").read_text().replace("@VERSION@.0", numeric), encoding="utf-8")
    icon = src.parents[1] / "assets/launcher/oceanbay.ico"
    resource = (src / "launcher.rc").read_text().replace("@NUMS@", nums).replace("@VERSION@", version)
    resource = resource.replace("@ICON@", str(icon).replace("\\", "\\\\"))
    (out / "launcher.rc").write_text(resource, encoding="ascii")
    subprocess.run([rc, "/nologo", "/fo", out / "launcher.res", out / "launcher.rc"], check=True)
    # Cargo supports both build/<crate>-<hash>/out and build/<crate>/<hash>/out.
    build_root = next((p for p in out.parents if p.name == "build"), None)
    profile = build_root.parent if build_root else out.parents[2]
    dest = profile / "oceanbay-desktop.exe"
    assemblies = ["System.Core", "System.Numerics", "System.Xml.Linq", "System.Web.Extensions", "System.IO.Compression",
                  "System.Windows.Forms", "WPF/PresentationCore", "WPF/PresentationFramework", "WPF/WindowsBase", "System.Xaml", "System.Management",
                  "System.Security", "System.Net.Http"]
    attrs = out / "version.cs"
    attrs.write_text('[assembly:System.Runtime.Versioning.TargetFramework(".NETFramework,Version=v4.8")]\n'
                     '[assembly:System.Reflection.AssemblyVersion("' + numeric + '")]\n'
                     '[assembly:System.Reflection.AssemblyInformationalVersion("' + version + '")]\n'
                     '[assembly:System.Reflection.AssemblyCompany("OceanBay")]\n'
                     '[assembly:System.Reflection.AssemblyProduct("OceanBay")]\n', encoding="ascii")
    codes = ("en", "fr", "es", "de", "it", "pt-BR", "ru", "pl", "zh-CN")
    locales = [src / "locales" / (code + ".json") for code in codes]
    locales += [src / "menu" / ("menu-" + code + ".json") for code in codes]
    locales += [src / "locales" / ("ux-" + code + ".json") for code in codes]
    locales += [src / "locales" / ("agents-" + code + ".json") for code in codes]
    art = src.parents[1] / "assets/launcher"
    check_texts(locales)
    resources = locales + [src / "controls.xaml", art / "oceanbay-art.jpg", art / "oceanbay.ico", art / "oceanbay-symbol.svg"]
    resources += sorted((art / "fonts").glob("*.ttf"))
    resources += [src.parents[2] / "assets/achievements/achievements.txt", src.parents[2] / "assets/achievements/icons.rgb"]
    resources.append(src / "brand-marks.json")
    resources.append(src / "contract" / "graphics-contract.json")
    resources.append(src / "menu" / "regeneration.json")
    resources += sorted((src / "testdata").glob("case-*"))
    tokens = check_tokens(src.parents[1] / "design/tokens.json", src / "controls.xaml")
    check_shapes(src, src.parent / "setup")
    check_us_english(src / "locales/en.json", src / "locales/ux-en.json", src / "locales/agents-en.json", src / "menu/menu-en.json",
                     src.parent / "setup/locales/setup-en.json")
    resources.append(tokens)
    resources.append(src / "release-key.txt")
    sources = [*src.parent.rglob("*.rs"), *src.glob("*.cs")]
    switches = {key for path in sources for key in re.findall(
        rb"\bOCEANBAY_[A-Z][A-Z0-9_]+\b", path.read_bytes()
    ) if not any(word in key for word in (b"TOKEN", b"PASSWORD", b"SECRET", b"TEST_KEY"))}
    catalog = out / "diagnostic-switches.txt"
    catalog.write_bytes(b"\n".join(sorted(switches)))
    resources.append(catalog)
    tester, tester_sources = [], []
    if os.environ.get("OCEANBAY_TESTER_BUILD") == "1":
        build_key = os.environ.get("OCEANBAY_BUILD_PUBLIC", "")
        if not re.fullmatch("[0-9a-f]{3968}", build_key) or any(
                not any(bytes.fromhex(build_key[a:b])) for a, b in ((0, 64), (64, 3968))):
            raise SystemExit("A dedicated tester-build key is required")
        secrets = out / "tester-secrets.cs"
        secrets.write_text("namespace OceanBay { internal static class TesterSecrets { internal const string BuildKey = "
                           + json.dumps(build_key) + "; } }\n", encoding="ascii")
        tester, tester_sources = ["/define:TESTER;OCEANBAY_PC_BIND"], [secrets]
    symbols = os.environ.get("OCEANBAY_RELEASE_PDB") == "1"
    debug = ["/debug:pdbonly"] if symbols else []
    csc(framework, out / "oceanbay-desktop.rsp",
        ["/nologo", "/target:winexe", "/platform:x64", "/optimize+", *debug, *tester,
         "/utf8output", "/codepage:65001", "/win32manifest:" + str(manifest), "/win32icon:" + str(icon),
         "/out:" + str(out / dest.name), *["/reference:" + str(framework / (a + ".dll")) for a in assemblies],
         *["/resource:" + str(p) + "," + p.name for p in resources],
         attrs, *tester_sources, *sorted(src.glob("*.cs"))])
    tool = out / "oceanbay-nvprofile.exe"
    csc(framework, out / "oceanbay-nvprofile.rsp",
        ["/nologo", "/target:exe", "/platform:x64", "/optimize+", *debug,
         "/utf8output", "/codepage:65001", "/win32icon:" + str(icon), "/out:" + str(tool),
         "/reference:" + str(framework / "System.Core.dll"),
         attrs, src / "NvProfile.cs", src.parent / "nvprofile" / "Program.cs"])
    for image in (out / dest.name, tool):
        if symbols:
            pdb = image.with_suffix(".pdb")
            data = image.read_bytes()
            path = str(pdb.resolve()).encode("utf-8") + b"\0"
            offset = data.lower().find(path.lower())
            if offset < 24 or data[offset-24:offset-20] != b"RSDS":
                raise ValueError(f"unexpected CodeView path in {image.name}")
            data = data[:offset] + pdb.name.encode("ascii").ljust(len(path), b"\0") + data[offset+len(path):]
            image.write_bytes(data)
            shutil.copyfile(pdb, dest.with_name(pdb.name))
        shutil.copyfile(image, dest.with_name(image.name))

if __name__ == "__main__":
    build(Path(sys.argv[1]), sys.argv[2])

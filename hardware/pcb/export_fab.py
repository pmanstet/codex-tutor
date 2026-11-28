"""Export carrier plots and separate plated and non-plated NC drills."""
from pathlib import Path
import re
import zipfile

ROOT = Path(__file__).parent
BOARD = (ROOT / "carrier.kicad_pcb").read_text()
OUT = ROOT / "fabrication"


def coordinates(x, y):
    return f"X{round(float(x)*1e6)}Y{round((65-float(y))*1e6)}"


def gerber(name, function, apertures, commands):
    data = ["G04 Weather station carrier*", "%FSLAX46Y46*%", "%MOMM*%",
            f"%TF.FileFunction,{function}*%", "%LPD*%"]
    data.extend(f"%ADD{code}C,{diameter:.3f}*%" for code, diameter in apertures.items())
    data.extend(["G01*", *commands, "M02*"])
    (OUT / name).write_text("\n".join(data) + "\n")


def drill(name, diameter, holes):
    rows = ["M48", "METRIC", f"T01C{diameter:.3f}", "%", "G90", "T01"]
    rows.extend(f"X{x:.3f}Y{65-y:.3f}" for x, y in holes)
    rows.append("M30")
    (OUT / name).write_text("\n".join(rows) + "\n")


def main():
    OUT.mkdir(exist_ok=True)
    plated = []
    non_plated = []
    origin_x = origin_y = 0.0
    for line in BOARD.splitlines():
        if line.lstrip().startswith("(footprint"):
            origin_x, origin_y = map(float, re.search(r"\(at (\S+) ([^)]+)\)", line).groups())
        if "(pad " in line:
            x, y = map(float, re.search(r"\(at (\S+) ([^)]+)\)", line).groups())
            holes = non_plated if "np_thru_hole" in line else plated
            holes.append((origin_x + x, origin_y + y))

    drill("carrier-PTH.drl", 1.0, plated)
    drill("carrier-NPTH.drl", 3.2, non_plated)
    for layer, side, position in [("F.Cu", "top", "L1,Top"), ("B.Cu", "bottom", "L2,Bot")]:
        plots = ["D10*", *(coordinates(x, y) + "D03*" for x, y in plated)]
        for line in BOARD.splitlines():
            if "(segment " not in line or f'"{layer}"' not in line:
                continue
            start = re.search(r"\(start (\S+) ([^)]+)\)", line).groups()
            end = re.search(r"\(end (\S+) ([^)]+)\)", line).groups()
            plots.extend(["D11*" if "(width 0.25)" in line else "D12*",
                          coordinates(*start) + "D02*", coordinates(*end) + "D01*"])
        gerber(f"carrier-{side}-copper.gbr", f"Copper,{position}", {10:1.7, 11:0.25, 12:0.40}, plots)
        openings = ["D10*", *(coordinates(x, y) + "D03*" for x, y in plated),
                    "D11*", *(coordinates(x, y) + "D03*" for x, y in non_plated)]
        gerber(f"carrier-{side}-mask.gbr", "Soldermask," + position.split(",")[1], {10:1.8, 11:3.4}, openings)

    outline = [(0,0), (90,0), (90,65), (0,65), (0,0)]
    gerber("carrier-outline.gbr", "Profile,NP", {10:0.05},
           ["D10*", coordinates(*outline[0])+"D02*",
            *(coordinates(*point)+"D01*" for point in outline[1:])])
    files = sorted(OUT.glob("carrier-*"))
    with zipfile.ZipFile(ROOT / "carrier-fabrication.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        for path in files:
            archive.write(path, path.name)


if __name__ == "__main__":
    main()

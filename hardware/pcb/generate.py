"""Generate the two-layer, through-hole weather station carrier."""
from collections import defaultdict, deque
from math import hypot
from pathlib import Path
from random import Random

PITCH = 0.635
GROUPS = {
    "J1": (12, 12, ["", "", "", "", "", "SDA", "SCL", "", "", "", "", "", "", "SCK", "MOSI", "MISO", "RF_CS", "", "RF_RESET", "RF_IRQ"], 4, 0),
    "J2": (12, 40, ["", "VSYS", "GND", "", "3V3", "", "", "", "", "", "", "", "", "", "BUTTON", "EPD_BUSY", "EPD_RESET", "", "EPD_DC", "EPD_CS"], 4, 0),
    "J3": (105, 12, ["3V3", "GND", "SCK", "MOSI", "MISO", "RF_CS", "RF_RESET", "RF_IRQ"], 0, 4),
    "J4": (124, 12, ["3V3", "GND", "SCK", "MOSI", "EPD_CS", "EPD_DC", "EPD_RESET", "EPD_BUSY"], 0, 4),
    "J5": (36, 66, ["3V3", "GND", "SDA", "SCL"], 4, 0),
    "J6": (36, 82, ["LOAD", "GND"], 4, 0),
    "J7": (89, 78, ["BUTTON", "GND"], 4, 0),
    "D1": (18, 66, ["LOAD", "VSYS"], 0, 12),
    "R1": (90, 12, ["3V3", "RF_CS"], 0, 12),
    "R2": (112, 57, ["3V3", "EPD_CS"], 0, 12),
    "R3": (72, 78, ["3V3", "BUTTON"], 0, 12),
    "C1": (95, 43, ["3V3", "GND"], 0, 4),
    "C2": (105, 53, ["3V3", "GND"], 0, 4),
}
NETS = sorted({net for _, _, nets, _, _ in GROUPS.values() for net in nets if net})
NUM = {net: i for i, net in enumerate(NETS, 1)}
PADS = defaultdict(list)
BLOCKED = {}
HOLES = [(4, 4), (86, 4), (4, 61), (86, 61)]


def xy(x, y):
    return f"{x * PITCH:.3f} {y * PITCH:.3f}"


def route(net):
    """Join pads to a growing tree using two layers and plated pads as transitions."""
    tree = set()
    segments = set()
    for x, y in PADS[net]:
        roots = [(x, y, 0), (x, y, 1)]
        if not tree:
            tree.update(roots)
            continue
        queue = deque(roots)
        prev = dict.fromkeys(roots)
        while queue:
            point = queue.popleft()
            if point in tree:
                break
            a, b, z = point
            neighbors = [(a-1,b,z), (a+1,b,z), (a,b-1,z), (a,b+1,z)]
            if (a, b) in PADS[net]:
                neighbors.append((a,b,1-z))
            for nx, ny, nz in neighbors:
                candidate = nx, ny, nz
                if (2 <= nx <= 139 and 2 <= ny <= 100 and candidate not in prev
                        and BLOCKED.get(candidate, net) == net):
                    queue.append(candidate)
                    prev[candidate] = point
        else:
            raise RuntimeError(f"Unable to route {net} to {(x, y)}")
        while prev[point] is not None:
            parent = prev[point]
            if point[2] == parent[2]:
                segments.add(tuple(sorted((point, parent))))
            tree.add(point)
            point = parent
        tree.update(roots)
    for point in tree:
        BLOCKED[point] = net
    return segments


def main():
    lines = ['(kicad_pcb (version 20240108) (generator "weather_carrier")',
             ' (general (thickness 1.6)) (paper "A4")',
             ' (layers (0 "F.Cu" signal) (31 "B.Cu" signal) (37 "F.SilkS" user) (44 "Edge.Cuts" user))',
             ' (setup (pad_to_mask_clearance 0))']
    lines.extend(f' (net {number} "{net}")' for net, number in NUM.items())
    lines.append(' (gr_rect (start 0 0) (end 90 65) (stroke (width 0.05) (type default)) (fill none) (layer "Edge.Cuts"))')
    for i, (x, y) in enumerate(HOLES, 1):
        lines.append(f' (footprint "MountingHole" (layer "F.Cu") (at {x} {y})'
                     f' (property "Reference" "H{i}" (at 0 -2.6) (layer "F.SilkS") (effects (font (size 1 1) (thickness 0.15))))'
                     ' (pad "" np_thru_hole circle (at 0 0) (size 3.2 3.2) (drill 3.2) (layers "*.Cu" "*.Mask")))')
        for a in range(142):
            for b in range(103):
                if hypot(a * PITCH - x, b * PITCH - y) < 3.3:
                    for layer in range(2):
                        BLOCKED[a,b,layer] = ""

    for ref, (x, y, nets, dx, dy) in GROUPS.items():
        lines.append(f' (footprint "Carrier:{ref}" (layer "F.Cu") (at {xy(x,y)})'
                     f' (property "Reference" "{ref}" (at 0 -1.8) (layer "F.SilkS")'
                     ' (effects (font (size 1 1) (thickness 0.15))))')
        for index, net in enumerate(nets):
            a, b = x + index * dx, y + index * dy
            if net:
                PADS[net].append((a,b))
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    for z in range(2):
                        BLOCKED[a+ox,b+oy,z] = net
            binding = f' (net {NUM[net]} "{net}")' if net else ""
            lines.append(f'  (pad "{index+1}" thru_hole circle (at {xy(index*dx,index*dy)})'
                         f' (size 1.7 1.7) (drill 1) (layers "*.Cu" "*.Mask"){binding})')
        lines.append(' )')
    keepouts = BLOCKED.copy()
    order = NETS.copy()
    random = Random(5)
    for _ in range(300):
        BLOCKED.clear()
        BLOCKED.update(keepouts)
        random.shuffle(order)
        try:
            routes = {net: route(net) for net in order}
        except RuntimeError:
            continue
        break
    else:
        raise RuntimeError("No complete route found")
    for net, segments in routes.items():
        for (x, y, z), (a, b, _) in sorted(segments):
            layer = ("F.Cu", "B.Cu")[z]
            width = "0.40" if net in {"3V3", "GND", "VSYS", "LOAD"} else "0.25"
            lines.append(f' (segment (start {xy(x,y)}) (end {xy(a,b)}) (width {width}) (layer "{layer}") (net {NUM[net]}))')
    lines.append(')')
    Path(__file__).with_name("carrier.kicad_pcb").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()

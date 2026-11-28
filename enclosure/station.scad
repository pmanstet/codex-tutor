// Units in mm. Set part to body, lid, window, or all.
part = "all";
$fn = 64;
w = 164;
d = 184;
h = 41;
screws = [[6,6],[158,6],[6,92],[158,92],[6,178],[158,178]];
panel = [136,112,2.7];
tray = [11,63];
fit = 0.6;

module body() {
    difference() {
        union() {
            difference() {
                cube([w,d,h]);
                translate([3,3,3]) cube([w-6,d-6,h]);
            }
            for (p=screws) translate([p.x,p.y,3]) cylinder(d=9,h=h-3);
            for (x=[12,94], y=[12,69])
                translate([x,y,3]) cylinder(d=7,h=6);
            translate([37,25,-7]) cube([32,30,7]);
        }
        for (p=screws) translate([p.x,p.y,31]) cylinder(d=3.9,h=11);
        for (x=[12,94], y=[12,69])
            translate([x,y,5]) cylinder(d=2.7,h=5);
        // Blind mounting socket, sized for a bonded M6 metal nut.
        translate([53,40,-8]) rotate([0,0,30]) cylinder(d=11.8,h=7,$fn=6);
        // Cable glands in lower wall.
        for (x=[22,40,83])
            translate([x,4,14]) rotate([90,0,0]) cylinder(d=12.2,h=5);
    }
}

module lid() {
    difference() {
        union() {
            cube([w,d,5]);
            // Raised tray keeps the panel separated from the electronics.
            for (x=[0,panel.x+fit+3])
                translate([tray.x+x,tray.y,4.9]) cube([3,panel.y+fit+6,6]);
            for (y=[0,panel.y+fit+3])
                translate([tray.x,tray.y+y,4.9]) cube([panel.x+fit+6,3,6]);
        }
        // Cable notch at the end of the right rail.
        translate([tray.x+panel.x, tray.y+10,5]) cube([9,9,7]);
        for (p=screws) translate([p.x,p.y,-1]) cylinder(d=3.3,h=7);
        translate([25,28,-1]) cube([50,25,7]);
        translate([21,24,3]) cube([58,33,3]);
        translate([110,42,-1]) cylinder(d=12.2,h=7);
        // Cut gasket from silicone sheet using the perimeter as a template.
    }
}

if (part=="body" || part=="all") body();
if (part=="lid") lid();
if (part=="all") translate([w+10,0,0]) lid();
if (part=="window") cube([57.6,32.6,1.8]);

import re
import sys
from pathlib import Path

SOURCE = Path(sys.argv[1]) / "src"
PROBE = """    pub fn hex(code: u32) -> Self {
        let target = u32::from_str_radix(&std::env::var("PROBE_HEX").unwrap(), 16).unwrap();
        if code == target { Color::WHITE } else { Color::BLACK }
    }

    #[allow(dead_code)]
    fn original_hex(code: u32) -> Self {
"""
SILENCED = ("SHEEN", "FRESNEL", "FILM_GRAIN", "CLARITY")

color = (SOURCE / "color.rs").read_text().replace("    pub fn hex(code: u32) -> Self {\n", PROBE, 1)
color = re.sub(r"(pub fn dense\(self, )density(: f32\) -> Self \{\n).*?\n", r"\1_density\2        self\n", color, count=1)
(SOURCE / "color.rs").write_text(color)

render = (SOURCE / "render.rs").read_text().replace("* surface.glint;", "* 0.0;")
for name in SILENCED:
    render = re.sub(rf"const {name}: f32 = [\d.]+;", f"const {name}: f32 = 0.0;", render)
(SOURCE / "render.rs").write_text(render)

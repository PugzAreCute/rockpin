/*
 *     rockpin - thin GRF abstraction layer to allow Rockchip GPIOs to be biased
 *     Copyright (C) 2025 PugzAreCute
 *
 *     This program is free software; you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation; either version 2 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License along
 *     with this program; if not, see <https://www.gnu.org/licenses/>.
 */

use std::fs;

/// SoC-specific register layout
pub struct Soc {
    pub sysgrf_base: usize,
    pub pull_offsets: &'static [usize; 16],
    pub inen_offsets: &'static [usize; 16],
}

pub const RK356X: Soc = Soc {
    sysgrf_base: 0xFDC60000,
    pull_offsets: &[
        0x80, 0x84, 0x88, 0x8C,
        0x90, 0x94, 0x98, 0x9C,
        0xA0, 0xA4, 0xA8, 0xAC,
        0xB0, 0xB4, 0xB8, 0xBC,
    ],
    inen_offsets: &[
        0xC0, 0xC4, 0xC8, 0xCC,
        0xD0, 0xD4, 0xD8, 0xDC,
        0xE0, 0xE4, 0xE8, 0xEC,
        0xF0, 0xF4, 0xF8, 0xFC,
    ],
};

pub fn detect_soc() -> Option<&'static Soc> {
    let compat = fs::read_to_string("/proc/device-tree/compatible").ok()?;
    if compat.contains("rockchip,rk3568") || compat.contains("rockchip,rk3566") {
        return Some(&RK356X);
    }
    None
}

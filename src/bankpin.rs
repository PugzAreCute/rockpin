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

const BANK_NAMES: [&str; 16] = [
    "1A","1B","1C","1D",
    "2A","2B","2C","2D",
    "3A","3B","3C","3D",
    "4A","4B","4C","4D",
];

/// Represents a bank+pin index
#[derive(Debug, Clone, Copy)]
pub struct BankPin {
    pub bank_idx: usize,
    pub pin: usize,
}

impl BankPin {
    /// Parse a string like `"1A0"` or `"3C7"` into a `BankPin`
    pub fn parse(s: &str) -> Option<Self> {
        if s.len() < 3 {
            return None;
        }
        let bank_num = s.chars().nth(0)?.to_digit(10)? as usize;
        let bank_letter = s.chars().nth(1)?;
        let pin_str: String = s.chars().skip(2).collect();
        let pin = pin_str.parse::<usize>().ok()?;
        if pin > 7 {
            return None;
        }

        let letter_idx = match bank_letter {
            'A' => 0,
            'B' => 1,
            'C' => 2,
            'D' => 3,
            _ => return None,
        };

        let bank_idx = (bank_num - 1) * 4 + letter_idx;
        if bank_idx >= 16 {
            return None;
        }

        Some(Self { bank_idx, pin })
    }

    pub fn name(&self) -> &'static str {
        BANK_NAMES[self.bank_idx]
    }
}

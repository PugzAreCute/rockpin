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

mod soc;
mod gpio;
mod bankpin;

pub use crate::soc::{detect_soc, Soc};
pub use crate::gpio::{RkGpio, PullMode, InputMode};
pub use crate::bankpin::BankPin;

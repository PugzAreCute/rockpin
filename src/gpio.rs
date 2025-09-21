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

use std::fs::OpenOptions;
use std::io;
use std::os::unix::io::AsRawFd;
use std::ptr;

use libc::{mmap, munmap, MAP_SHARED, PROT_READ, PROT_WRITE};

use crate::soc::{detect_soc, Soc};
use crate::bankpin::BankPin;

const PAGE_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PullMode {
    None     = 0b00,
    PullUp   = 0b01,
    PullDown = 0b10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InputMode {
    Disabled   = 0b00,
    NonSchmitt = 0b01,
    Schmitt    = 0b10,
}

pub struct RkGpio {
    soc: &'static Soc,
}

impl RkGpio {
    pub fn new() -> io::Result<Self> {
        if let Some(soc) = detect_soc() {
            Ok(Self { soc })
        } else {
            Err(io::Error::new(io::ErrorKind::Other, "unsupported SoC"))
        }
    }

    pub fn set_pull(&self, pin: BankPin, mode: PullMode) -> io::Result<()> {
        // Check input mode first
        let input_mode = self.get_input(pin)?;
        if input_mode == InputMode::Disabled {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("Cannot set pull on disabled input pin {}", pin.name()),
            ));
        }

        let reg_addr = self.soc.sysgrf_base + self.soc.pull_offsets[pin.bank_idx];
        write_reg(reg_addr, pin.pin, mode as u32)
    }

    /// Read back pull mode of a pin
    pub fn get_pull(&self, pin: BankPin) -> io::Result<PullMode> {
        let reg_addr = self.soc.sysgrf_base + self.soc.pull_offsets[pin.bank_idx];
        let val = read_reg(reg_addr, pin.pin)?;
        Ok(match val {
            0b01 => PullMode::PullUp,
            0b10 => PullMode::PullDown,
            _    => PullMode::None,
        })
    }

    pub fn set_input(&self, pin: BankPin, mode: InputMode) -> io::Result<()> {
        let reg_addr = self.soc.sysgrf_base + self.soc.inen_offsets[pin.bank_idx];
        write_reg(reg_addr, pin.pin, mode as u32)
    }

    /// Read back input mode of a pin
    pub fn get_input(&self, pin: BankPin) -> io::Result<InputMode> {
        let reg_addr = self.soc.sysgrf_base + self.soc.inen_offsets[pin.bank_idx];
        let val = read_reg(reg_addr, pin.pin)?;
        Ok(match val {
            0b01 => InputMode::NonSchmitt,
            0b10 => InputMode::Schmitt,
            _    => InputMode::Disabled,
        })
    }
}

fn write_reg(reg_addr: usize, pin: usize, val_bits: u32) -> io::Result<()> {
    let shift = pin * 2;
    let mask = 0b11u32 << shift;
    let value = val_bits << shift;

    let write_val: u32 = (mask << 16) | (value & mask);

    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/mem")?;

    let page_addr = reg_addr & !(PAGE_SIZE - 1);
    let page_off = reg_addr - page_addr;

    unsafe {
        let map = mmap(
            ptr::null_mut(),
            PAGE_SIZE,
            PROT_READ | PROT_WRITE,
            MAP_SHARED,
            f.as_raw_fd(),
            page_addr as i64,
        );
        if map == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }

        let reg_ptr = (map as *mut u32).add(page_off / 4);
        reg_ptr.write_volatile(write_val);

        munmap(map, PAGE_SIZE);
    }

    Ok(())
}

fn read_reg(reg_addr: usize, pin: usize) -> io::Result<u32> {
    let shift = pin * 2;
    let mask = 0b11u32 << shift;

    let f = OpenOptions::new()
        .read(true)
        .open("/dev/mem")?;

    let page_addr = reg_addr & !(PAGE_SIZE - 1);
    let page_off = reg_addr - page_addr;

    let val: u32;

    unsafe {
        let map = mmap(
            ptr::null_mut(),
            PAGE_SIZE,
            PROT_READ,
            MAP_SHARED,
            f.as_raw_fd(),
            page_addr as i64,
        );
        if map == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }

        let reg_ptr = (map as *const u32).add(page_off / 4);
        let raw = reg_ptr.read_volatile();
        val = (raw & mask) >> shift;

        munmap(map as *mut _, PAGE_SIZE);
    }

    Ok(val)
}

/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

fn main() {
    std::process::exit(acta::cli::main(std::env::args().skip(1).collect()));
}

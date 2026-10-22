/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

fn main() {
    if std::env::args().nth(1).as_deref() == Some("supports") {
        return;
    }
    let result = serde_json::from_reader::<_, serde_json::Value>(std::io::stdin().lock())
        .map_err(|e| format!("malformed preprocessor input: {e}"))
        .and_then(|input| acta::render::preprocess(&input))
        .and_then(|book| {
            serde_json::to_writer(std::io::stdout().lock(), &book)
                .map_err(|e| format!("cannot emit the book: {e}"))
        });
    if let Err(problem) = result {
        eprintln!("mdbook-acta: {problem}");
        std::process::exit(1);
    }
}

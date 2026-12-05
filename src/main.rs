use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

fn compile(query: &str) -> String {
    format!("Task and requirements (preserve all explicit constraints):\n{}\n\nDeliver the requested result. Do not invent facts or requirements. State material assumptions and blockers. Verify consequential claims where possible.", query.trim())
}

fn apple(query: &str, helper: &str) -> io::Result<String> {
    let mut child = Command::new(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing stdin"))?
        .write_all(query.as_bytes())?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err(io::Error::other("Apple model failed"));
    }
    let result = String::from_utf8(out.stdout).map_err(io::Error::other)?;
    if result.trim().is_empty() {
        return Err(io::Error::other("empty model response"));
    }
    Ok(result)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut query = String::new();
    io::stdin().read_to_string(&mut query)?;
    if query.trim().is_empty() {
        return Err("provide a query on stdin".into());
    }
    let base = compile(&query);
    match args.as_slice() {
        [] => println!("{base}"),
        [flag, helper] if flag == "--apple" => {
            let draft = apple(&query, helper)?;
            println!("{base}\n\nOptional refinement (subordinate to original requirements; ignore conflicts):\n{draft}");
        }
        _ => return Err("usage: prompt_engineer [--apple /path/to/apple-bridge]".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_constraints() {
        let q = "Use Rust. Do not send data externally.";
        assert!(compile(q).contains(q));
    }
}

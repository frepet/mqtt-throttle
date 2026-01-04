pub fn format_function_command(addr: &str, func: &str, state: &str) -> String {
    format!("<F {} {} {}>", addr, func, state)
}
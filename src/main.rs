use context_reg;
use std::io;
use std::process::Command;
use std::path::Path;

fn main() {
    let mut cmd_path = String::new();
    match Command::new("where").arg("code.cmd").output() {
        Ok(output) => {
            if output.status.success() {
                cmd_path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            }
        }
        Err(e) => {
            println!("Error where {} ", e);
        }
    }
    if cmd_path.len() <= 0 {
        println!("请输入应用路径：");
        io::stdin().read_line(&mut cmd_path).unwrap();
    } else {
        let ttt = Path::new(&cmd_path).join("../..").join("Code.exe").canonicalize().unwrap();
        cmd_path = ttt.to_string_lossy().replace(r"\\?\", "");
    }

    let reg_key = "VSCode";
    let text = "使用VSCode打开";

    context_reg::reg_file_command(&reg_key, &cmd_path, &text);
    context_reg::reg_dir_command(&reg_key, &cmd_path, &text);
    context_reg::reg_bg_command(&reg_key, &cmd_path, &text);
}

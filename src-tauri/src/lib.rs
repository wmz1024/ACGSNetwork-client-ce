use std::fs;
use std::process::Command;
use std::path::Path;
use dirs;
use futures_util::StreamExt;
use reqwest;

// 检查 OOBE 是否已完成
#[tauri::command]
fn check_oobe_completed() -> Result<bool, String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let acgsnetwork_dir = documents_dir.join("acgsnetwork");
    let oobe_lock_file = acgsnetwork_dir.join("oobe.lock");
    
    Ok(oobe_lock_file.exists())
}

// 创建 acgsnetwork 目录
#[tauri::command]
fn create_acgsnetwork_dir() -> Result<(), String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let acgsnetwork_dir = documents_dir.join("acgsnetwork");
    
    if !acgsnetwork_dir.exists() {
        fs::create_dir_all(&acgsnetwork_dir)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    Ok(())
}

// 完成 OOBE，创建 oobe.lock 文件
#[tauri::command]
fn complete_oobe() -> Result<(), String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let acgsnetwork_dir = documents_dir.join("acgsnetwork");
    let oobe_lock_file = acgsnetwork_dir.join("oobe.lock");
    
    // 确保目录存在
    if !acgsnetwork_dir.exists() {
        fs::create_dir_all(&acgsnetwork_dir)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    // 创建 oobe.lock 文件
    fs::write(&oobe_lock_file, "OOBE completed")
        .map_err(|e| format!("创建 OOBE 锁文件失败: {}", e))?;
    
    Ok(())
}

// 检查 Java 版本
#[tauri::command]
fn check_java_version() -> Result<Option<String>, String> {
    // 尝试运行 java -version 命令
    match Command::new("java").arg("-version").output() {
        Ok(output) => {
            let version_output = String::from_utf8_lossy(&output.stderr);
            
            // 解析版本号
            if let Some(version_line) = version_output.lines().next() {
                if version_line.contains("version") {
                    // 提取版本号
                    if let Some(start) = version_line.find('"') {
                        if let Some(end) = version_line[start + 1..].find('"') {
                            let version = &version_line[start + 1..start + 1 + end];
                            
                            // 检查是否为 Java 17 或更高版本
                            if is_java_17_or_higher(version) {
                                return Ok(Some(version.to_string()));
                            }
                        }
                    }
                }
            }
            Ok(None)
        }
        Err(_) => Ok(None)
    }
}

// 检查 Java 版本是否为 17 或更高
fn is_java_17_or_higher(version: &str) -> bool {
    // 解析版本号，支持格式如 "17.0.1" 或 "1.8.0_291"
    if version.starts_with("1.") {
        // 旧版本格式 (Java 8 及之前)
        false
    } else {
        // 新版本格式 (Java 9+)
        if let Some(major_version_str) = version.split('.').next() {
            if let Ok(major_version) = major_version_str.parse::<u32>() {
                return major_version >= 17;
            }
        }
        false
    }
}

// 检查 cmcl.jar 是否存在
#[tauri::command]
fn check_cmcl_exists() -> Result<bool, String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let cmcl_path = documents_dir.join("acgsnetwork").join("cmcl.jar");
    Ok(cmcl_path.exists())
}

// 下载 cmcl.jar
#[tauri::command]
async fn download_cmcl() -> Result<(), String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let acgsnetwork_dir = documents_dir.join("acgsnetwork");
    let cmcl_path = acgsnetwork_dir.join("cmcl.jar");
    
    // 确保目录存在
    if !acgsnetwork_dir.exists() {
        fs::create_dir_all(&acgsnetwork_dir)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    // 下载文件
    let url = "https://static.v0.net.cn/cmcl.jar";
    let response = reqwest::get(url)
        .await
        .map_err(|e| format!("下载请求失败: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("下载失败，状态码: {}", response.status()));
    }
    
    let mut stream = response.bytes_stream();
    let mut file = fs::File::create(&cmcl_path)
        .map_err(|e| format!("创建文件失败: {}", e))?;
    
    use std::io::Write;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("下载数据失败: {}", e))?;
        file.write_all(&chunk)
            .map_err(|e| format!("写入文件失败: {}", e))?;
    }
    
    Ok(())
}

// 获取 cmcl.jar 文件大小
#[tauri::command]
fn get_cmcl_size() -> Result<u64, String> {
    let documents_dir = dirs::document_dir()
        .ok_or("无法获取 Documents 目录")?;
    
    let cmcl_path = documents_dir.join("acgsnetwork").join("cmcl.jar");
    
    if !cmcl_path.exists() {
        return Ok(0);
    }
    
    let metadata = fs::metadata(&cmcl_path)
        .map_err(|e| format!("获取文件信息失败: {}", e))?;
    
    Ok(metadata.len())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            check_oobe_completed,
            create_acgsnetwork_dir,
            complete_oobe,
            check_java_version,
            check_cmcl_exists,
            download_cmcl,
            get_cmcl_size
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

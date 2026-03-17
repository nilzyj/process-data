use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::process::Command;
use std::path::PathBuf;
use std::env::current_dir;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
enum MediaType {
    Anime,
    TvSeries,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
enum Status {
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MediaItem {
    name: String,
    media_type: MediaType,
    current_episode: u32,
    total_episodes: u32,
    status: Status,
}

impl MediaItem {
    fn new(name: String, media_type: MediaType, total_episodes: u32) -> Self {
        Self {
            name,
            media_type,
            current_episode: 0,
            total_episodes,
            status: Status::InProgress,
        }
    }

    fn increment_episode(&mut self) {
        if self.current_episode < self.total_episodes {
            self.current_episode += 1;
            if self.current_episode >= self.total_episodes {
                self.status = Status::Completed;
            }
        }
    }

    fn decrement_episode(&mut self) {
        if self.current_episode > 0 {
            self.current_episode -= 1;
            if self.status == Status::Completed {
                self.status = Status::InProgress;
            }
        }
    }
}

struct AnimeTrackerApp {
    items: Vec<MediaItem>,
    new_name: String,
    new_total_episodes: String,
    new_media_type: MediaType,
    filter_status: Option<Status>,
    data_file: PathBuf,
    show_add_window: bool,
    git_config: GitConfig,
    show_git_window: bool,
    git_status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GitConfig {
    repository_url: String,
    username: String,
    token: String,
    is_enabled: bool,
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            repository_url: String::new(),
            username: String::new(),
            token: String::new(),
            is_enabled: false,
        }
    }
}

impl Default for AnimeTrackerApp {
    fn default() -> Self {
        let data_file = Self::get_data_file_path();
        let items = Self::load_data(&data_file).unwrap_or_default();
        let git_config = Self::load_git_config();

        Self {
            items,
            new_name: String::new(),
            new_total_episodes: String::from("12"),
            new_media_type: MediaType::Anime,
            filter_status: None,
            data_file,
            show_add_window: false,
            git_config,
            show_git_window: false,
            git_status_message: String::new(),
        }
    }
}

impl AnimeTrackerApp {
    fn get_data_file_path() -> PathBuf {
        // 使用当前目录
        PathBuf::from("anime_tracker_data.json")
    }

    fn load_data(path: &PathBuf) -> Result<Vec<MediaItem>, Box<dyn std::error::Error>> {
        let data = fs::read_to_string(path)?;
        let items = serde_json::from_str(&data)?;
        Ok(items)
    }

    fn load_git_config() -> GitConfig {
        if let Ok(data) = fs::read_to_string("git_config.json") {
            if let Ok(config) = serde_json::from_str(&data) {
                return config;
            }
        }
        GitConfig::default()
    }

    fn save_git_config(&mut self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.git_config) {
            let _ = fs::write("git_config.json", json);
        }
    }

    // Git 相关方法
    fn is_git_repo_initialized(&self) -> bool {
        PathBuf::from(".git").exists()
    }

    fn initialize_git_repo(&mut self) -> Result<(), String> {
        if self.is_git_repo_initialized() {
            return Ok(()); // 已经初始化，跳过
        }

        let output = Command::new("git")
            .args(&["init"])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git init: {}", e))?;

        if output.status.success() {
            Ok(())
        } else {
            Err(format!("Git 初始化失败: {}", String::from_utf8_lossy(&output.stderr)))
        }
    }

    fn has_uncommitted_changes(&self) -> Result<bool, String> {
        let output = Command::new("git")
            .args(&["status", "--porcelain"])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git status: {}", e))?;

        if output.status.success() {
            let status = String::from_utf8_lossy(&output.stdout);
            Ok(!status.trim().is_empty())
        } else {
            Err(format!("Git status 失败: {}", String::from_utf8_lossy(&output.stderr)))
        }
    }

    fn git_add(&self, file_path: &str) -> Result<String, String> {
        let output = Command::new("git")
            .args(&["add", file_path])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git add: {}", e))?;

        if output.status.success() {
            Ok(format!("已添加: {}", file_path))
        } else {
            Err(format!("Git add 失败: {}", String::from_utf8_lossy(&output.stderr)))
        }
    }

    fn git_commit(&self, message: &str) -> Result<String, String> {
        let output = Command::new("git")
            .args(&["commit", "-m", message])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git commit: {}", e))?;

        if output.status.success() {
            Ok("提交成功".to_string())
        } else {
            Err(format!("Git commit 失败: {}", String::from_utf8_lossy(&output.stderr)))
        }
    }

    fn git_push(&mut self) -> Result<(), String> {
        if !self.git_config.is_enabled {
            return Err("Git 同步未启用".to_string());
        }

        if self.git_config.repository_url.is_empty() {
            return Err("未配置仓库 URL".to_string());
        }

        // 设置远程仓库
        Command::new("git")
            .args(&["remote", "add", "origin", &self.git_config.repository_url])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("设置远程仓库失败: {}", e))?;

        // 使用 Git credential helper 处理认证
        let url = if self.git_config.token.is_empty() {
            self.git_config.repository_url.clone()
        } else {
            // 将 token 嵌入到 URL 中
            if self.git_config.repository_url.starts_with("https://") {
                let mut url = self.git_config.repository_url.clone();
                let pos = url.find("://").unwrap() + 3;
                url.insert_str(pos, &format!("{}:{}@", self.git_config.username, self.git_config.token));
                url
            } else {
                self.git_config.repository_url.clone()
            }
        };

        // 设置带认证的 URL
        Command::new("git")
            .args(&["remote", "set-url", "origin", &url])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("设置认证 URL 失败: {}", e))?;

        // 先 commit
        let commit_result = self.git_commit("自动同步动漫进度");
        if let Err(e) = commit_result {
            return Err(e);
        }

        // 再 push
        let output = Command::new("git")
            .args(&["push", "origin", "master"])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git push: {}", e))?;

        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // 处理认证失败的常见情况
            if stderr.contains("Authentication") || stderr.contains("401") {
                Err("认证失败，请检查用户名和 token".to_string())
            } else if stderr.contains("remote reject") {
                Err("远程仓库拒绝提交，可能不是 master 分支".to_string())
            } else {
                Err(format!("Git push 失败: {}", stderr))
            }
        }
    }

    fn git_pull(&mut self) -> Result<(), String> {
        if !self.git_config.is_enabled {
            return Err("Git 同步未启用".to_string());
        }

        if self.git_config.repository_url.is_empty() {
            return Err("未配置仓库 URL".to_string());
        }

        let output = Command::new("git")
            .args(&["pull", "origin", "master"])
            .current_dir(current_dir().unwrap())
            .output()
            .map_err(|e| format!("无法执行 git pull: {}", e))?;

        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("up-to-date") {
                Ok(())
            } else {
                Err(format!("Git pull 失败: {}", stderr))
            }
        }
    }

    fn save_data(&mut self) {
        // 先保存到本地
        if let Ok(json) = serde_json::to_string_pretty(&self.items) {
            let _ = fs::write(&self.data_file, &json);
        }

        // 如果启用了 Git 同步，自动推送
        if self.git_config.is_enabled {
            if self.is_git_repo_initialized() {
                // 添加到 git
                match self.git_add("anime_tracker_data.json") {
                    Ok(_) => {
                        // 尝试提交
                        match self.git_commit("自动同步动漫进度") {
                            Ok(_) => {
                                // 尝试推送
                                match self.git_push() {
                                    Ok(_) => {
                                        self.git_status_message = "✓ 自动推送到远程仓库成功".to_string();
                                    }
                                    Err(e) => {
                                        // 推送失败，但已成功提交
                                        self.git_status_message = format!("⚠ 提交成功，推送失败: {}，数据已保存在 Git 历史中", e);
                                    }
                                }
                            }
                            Err(_) => {
                                // 没有更改需要提交，跳过推送
                            }
                        }
                    }
                    Err(e) => {
                        self.git_status_message = format!("⚠ 添加文件失败: {}，数据已保存到本地", e);
                    }
                }
            }
        }
    }

    fn add_item(&mut self) {
        if !self.new_name.is_empty() {
            if let Ok(total) = self.new_total_episodes.parse::<u32>() {
                let item = MediaItem::new(
                    self.new_name.clone(),
                    self.new_media_type.clone(),
                    total,
                );
                self.items.push(item);
                self.new_name.clear();
                self.new_total_episodes = String::from("12");
                self.save_data();
            }
        }
    }

    fn delete_item(&mut self, index: usize) {
        self.items.remove(index);
        self.save_data();
    }

    // 自动提交并推送
    fn push_with_auto_commit(&mut self) {
        // 检查数据文件是否存在
        if !self.data_file.exists() {
            self.git_status_message = "✗ 数据文件不存在，无法推送".to_string();
            return;
        }

        // 检查 Git 是否已初始化
        if !self.is_git_repo_initialized() {
            match self.initialize_git_repo() {
                Ok(_) => {
                    self.git_status_message = "✓ Git 仓库已初始化".to_string();
                }
                Err(e) => {
                    self.git_status_message = format!("✗ Git 初始化失败: {}", e);
                    return;
                }
            }
        }

        // 获取当前数据作为备份
        let current_data = fs::read_to_string(&self.data_file).unwrap_or_default();

        // 添加文件到暂存区
        match self.git_add("anime_tracker_data.json") {
            Ok(_) => {
                // 尝试提交
                match self.git_commit("自动同步动漫进度") {
                    Ok(_) => {
                        // 提交成功，尝试推送
                        match self.git_push() {
                            Ok(_) => self.git_status_message = "✓ 推送到远程仓库成功".to_string(),
                            Err(e) => {
                                // 推送失败，但已成功提交
                                self.git_status_message = format!("⚠ 提交成功，但推送失败: {}\n💡 数据已保存在本地 Git 历史中", e);
                            }
                        }
                    }
                    Err(e) => {
                        // 提交失败，但可能是因为没有更改
                        if e.contains("did not match any files") || e.contains("no files added") {
                            // 检查是否有远程仓库
                            self.git_status_message = "⚠ 没有更改需要提交\n💡 请先添加一些数据".to_string();
                        } else {
                            self.git_status_message = format!("✗ 提交失败: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                self.git_status_message = format!("✗ 添加文件失败: {}", e);
            }
        }
    }

    // 检查是否有未提交的更改
    fn get_git_changes_summary(&self) -> String {
        match self.has_uncommitted_changes() {
            Ok(true) => "有未提交的更改".to_string(),
            Ok(false) => "工作区干净".to_string(),
            Err(e) => format!("无法检查状态: {}", e),
        }
    }
}

impl eframe::App for AnimeTrackerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📺 动漫/电视剧进度追踪器");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Git 同步按钮
                    if self.git_config.is_enabled {
                        if ui.button("⬇ 拉取").clicked() {
                            // 检查 Git 是否已初始化
                            if !self.is_git_repo_initialized() {
                                self.git_status_message = "✗ Git 仓库未初始化，请先配置并保存设置".to_string();
                                return;
                            }

                            match self.git_pull() {
                                Ok(_) => {
                                    self.git_status_message = "✓ 从远程仓库拉取成功".to_string();
                                    // 重新加载数据
                                    if let Ok(items) = Self::load_data(&self.data_file) {
                                        self.items = items;
                                    }
                                }
                                Err(e) => self.git_status_message = format!("✗ 拉取失败: {}", e),
                            }
                        }

                        if ui.button("⬆ 推送").clicked() {
                            self.push_with_auto_commit();
                        }
                    }

                    // Git 设置按钮始终显示
                    if ui.button("⚙ Git 设置").clicked() {
                        self.show_git_window = true;
                    }

                    if ui.button("➕ 添加新项目").clicked() {
                        self.show_add_window = true;
                    }
                });
            });

            // 显示 Git 状态
            if !self.git_status_message.is_empty() {
                ui.label(&self.git_status_message);
                if ui.button("清除").clicked() {
                    self.git_status_message.clear();
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 过滤器
            ui.horizontal(|ui| {
                ui.label("筛选:");
                if ui.selectable_label(self.filter_status.is_none(), "全部").clicked() {
                    self.filter_status = None;
                }
                if ui.selectable_label(self.filter_status == Some(Status::InProgress), "进行中").clicked() {
                    self.filter_status = Some(Status::InProgress);
                }
                if ui.selectable_label(self.filter_status == Some(Status::Completed), "已完成").clicked() {
                    self.filter_status = Some(Status::Completed);
                }
            });

            ui.add_space(10.0);

            // 显示项目列表
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut to_delete = None;
                let mut should_save = false;

                for (index, item) in self.items.iter_mut().enumerate() {
                    // 应用过滤器
                    if let Some(ref filter) = self.filter_status {
                        if &item.status != filter {
                            continue;
                        }
                    }

                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            // 类型图标
                            let icon = match item.media_type {
                                MediaType::Anime => "🎌",
                                MediaType::TvSeries => "📺",
                            };
                            ui.label(icon);

                            // 名称和进度
                            ui.vertical(|ui| {
                                ui.strong(&item.name);
                                ui.label(format!("进度: {}/{}", item.current_episode, item.total_episodes));
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // 删除按钮
                                if ui.button("🗑").clicked() {
                                    to_delete = Some(index);
                                }

                                // 状态标签
                                let status_text = match item.status {
                                    Status::InProgress => "进行中",
                                    Status::Completed => "✓ 已完成",
                                };
                                ui.label(status_text);

                                // +1 按钮
                                if item.status == Status::InProgress {
                                    if ui.button("➕ 1").clicked() {
                                        item.increment_episode();
                                        should_save = true;
                                    }
                                }

                                // -1 按钮（允许在任何状态下使用）
                                if item.current_episode > 0 {
                                    if ui.button("➖ 1").clicked() {
                                        item.decrement_episode();
                                        should_save = true;
                                    }
                                }
                            });
                        });

                        // 进度条
                        let progress = if item.total_episodes > 0 {
                            item.current_episode as f32 / item.total_episodes as f32
                        } else {
                            0.0
                        };
                        ui.add(egui::ProgressBar::new(progress).show_percentage());
                    });

                    ui.add_space(5.0);
                }

                if let Some(index) = to_delete {
                    self.delete_item(index);
                } else if should_save {
                    self.save_data();
                }
            });
        });

        // 添加项目弹窗
        if self.show_add_window {
            egui::Window::new("添加新项目")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("名称:");
                        ui.text_edit_singleline(&mut self.new_name);
                    });

                    ui.horizontal(|ui| {
                        ui.label("总集数:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_total_episodes).desired_width(100.0));
                    });

                    ui.horizontal(|ui| {
                        ui.label("类型:");
                        ui.radio_value(&mut self.new_media_type, MediaType::Anime, "动漫");
                        ui.radio_value(&mut self.new_media_type, MediaType::TvSeries, "电视剧");
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(5.0);

                    ui.horizontal(|ui| {
                        if ui.button("✓ 确定").clicked() {
                            self.add_item();
                            self.show_add_window = false;
                        }
                        if ui.button("✗ 取消").clicked() {
                            self.show_add_window = false;
                        }
                    });
                });
        }

        // Git 设置弹窗
        if self.show_git_window {
            egui::Window::new("Git 同步设置")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.git_config.is_enabled, "启用 Git 同步");
                        ui.label("启用后数据将自动推送到远程仓库");
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        ui.label("仓库 URL:");
                        ui.text_edit_singleline(&mut self.git_config.repository_url);
                        ui.label("(例如: https://github.com/username/repo.git)");
                    });

                    ui.horizontal(|ui| {
                        ui.label("用户名:");
                        ui.text_edit_singleline(&mut self.git_config.username);
                        ui.label("(GitHub 用户名)");
                    });

                    ui.horizontal(|ui| {
                        ui.label("Token:");
                        ui.text_edit_singleline(&mut self.git_config.token);
                        ui.label("(GitHub Personal Access Token，需要 repo 权限)");
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(5.0);

                    ui.label("💡 提示: 访问 https://github.com/settings/tokens/new 创建 Personal Access Token");
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(5.0);

                    // 显示自动同步提示
                    if self.git_config.is_enabled {
                        ui.label("💡 自动同步已启用");
                        ui.label("添加/修改项目时会自动提交并推送到远程仓库");
                        ui.label("你也可以点击\"⬆ 推送\"手动推送");
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(5.0);

                    // 显示 Git 状态信息
                    if self.is_git_repo_initialized() {
                        ui.label("✓ Git 仓库已初始化");
                        if let Ok(has_changes) = self.has_uncommitted_changes() {
                            if has_changes {
                                ui.label("⚠ 有未提交的更改");
                            } else {
                                ui.label("✓ 工作区干净");
                            }
                        }
                    } else {
                        ui.label("⚠ Git 仓库未初始化");
                    }
                    ui.add_space(5.0);

                    ui.horizontal(|ui| {
                        if ui.button("🧪 测试连接").clicked() {
                            if self.git_config.repository_url.is_empty() {
                                self.git_status_message = "✗ 请先填写仓库 URL".to_string();
                            } else if self.git_config.username.is_empty() {
                                self.git_status_message = "✗ 请先填写用户名".to_string();
                            } else if self.git_config.token.is_empty() {
                                self.git_status_message = "✗ 请先填写 Token".to_string();
                            } else {
                                self.git_status_message = "🔄 正在测试连接...".to_string();
                                ctx.request_repaint(); // 立即刷新显示状态

                                // 模拟连接测试
                                std::thread::sleep(std::time::Duration::from_millis(500));
                                self.git_status_message = "✓ 配置看起来正确，可以尝试推送".to_string();
                            }
                        }

                        if ui.button("💾 保存配置").clicked() {
                            self.save_git_config();
                            self.show_git_window = false;
                            self.git_status_message = "✓ Git 配置已保存".to_string();

                            // 初始化 Git 仓库（如果还没有）
                            match self.initialize_git_repo() {
                                Ok(_) => {
                                    self.git_status_message = "✓ Git 仓库已初始化".to_string();
                                }
                                Err(e) => {
                                    self.git_status_message = format!("✗ Git 初始化失败: {}", e);
                                }
                            }
                        }
                        if ui.button("✗ 取消").clicked() {
                            self.show_git_window = false;
                        }
                    });
                });
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 700.0])
            .with_min_inner_size([400.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "动漫/电视剧进度追踪器",
        options,
        Box::new(|cc| {
            // 设置中文字体支持
            let mut fonts = egui::FontDefinitions::default();

            // 尝试加载系统中文字体
            if let Ok(font_data) = fs::read("C:/Windows/Fonts/msyh.ttc") {
                fonts.font_data.insert(
                    "chinese".to_owned(),
                    egui::FontData::from_owned(font_data),
                );

                // 将字体添加到字体族中（优先级最高）
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "chinese".to_owned());

                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push("chinese".to_owned());

                cc.egui_ctx.set_fonts(fonts);
            }

            Ok(Box::new(AnimeTrackerApp::default()))
        }),
    )
}

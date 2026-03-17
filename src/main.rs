use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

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
}

impl Default for AnimeTrackerApp {
    fn default() -> Self {
        let data_file = PathBuf::from("anime_tracker_data.json");
        let items = Self::load_data(&data_file).unwrap_or_default();

        Self {
            items,
            new_name: String::new(),
            new_total_episodes: String::from("12"),
            new_media_type: MediaType::Anime,
            filter_status: None,
            data_file,
            show_add_window: false,
        }
    }
}

impl AnimeTrackerApp {
    fn load_data(path: &PathBuf) -> Result<Vec<MediaItem>, Box<dyn std::error::Error>> {
        let data = fs::read_to_string(path)?;
        let items = serde_json::from_str(&data)?;
        Ok(items)
    }

    fn save_data(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.items) {
            let _ = fs::write(&self.data_file, json);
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
}

impl eframe::App for AnimeTrackerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📺 动漫/电视剧进度追踪器");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("➕ 添加新项目").clicked() {
                        self.show_add_window = true;
                    }
                });
            });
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

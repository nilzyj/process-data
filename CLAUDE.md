# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a desktop application for tracking anime and TV series viewing progress. The app is written in Rust using the egui immediate-mode GUI framework with eframe as the application framework.

## Build and Development Commands

```bash
# Run the application in debug mode
cargo run

# Build release version (optimized)
cargo build --release
# Executable will be in: target/release/anime-tracker.exe

# Check code without building
cargo check

# Run with release optimizations (faster runtime)
cargo run --release
```

## Architecture

### Single-File Structure
All application code is in `src/main.rs`. The codebase uses a simple, monolithic structure appropriate for its size.

### Core Data Models

- **MediaType**: Enum for content type (`Anime` | `TvSeries`)
- **Status**: Enum for tracking state (`InProgress` | `Completed`)
- **MediaItem**: Main data structure containing:
  - `name`: String
  - `media_type`: MediaType
  - `current_episode`: u32
  - `total_episodes`: u32
  - `status`: Status
- **AnimeTrackerApp**: Main application state implementing `eframe::App`

### Application State (AnimeTrackerApp)

The main app struct contains:
- `items`: Vec<MediaItem> - all tracked media
- `new_name`, `new_total_episodes`, `new_media_type`: form inputs for adding items
- `filter_status`: Option<Status> - current filter selection
- `data_file`: PathBuf - path to JSON storage file

### Data Persistence

Data is stored in `anime_tracker_data.json` in the working directory (same folder as executable). The file uses pretty-printed JSON format serialized via serde_json. All mutations (`add_item`, `delete_item`, `increment_episode`) trigger automatic saves.

### UI Flow

The egui update loop renders:
1. Header
2. Add new item form (grouped UI)
3. Filter buttons (全部/进行中/已完成)
4. Scrollable list of items with:
   - Type icon (🎌 for Anime, 📺 for TV Series)
   - Name and progress display
   - Progress bar
   - "+1" button (only for InProgress items)
   - Status label
   - Delete button (🗑)

### Key Behaviors

- **Auto-completion**: When `current_episode` reaches `total_episodes`, status automatically changes to `Completed` (MediaItem::increment_episode:38-45)
- **Immediate persistence**: All data changes save immediately to disk
- **Filter application**: Filtering is done during render loop, not by modifying the underlying items vector (main.rs:165-168)

## Dependencies

- `eframe = "0.29"` - Application framework for egui
- `egui = "0.29"` - Immediate mode GUI library
- `serde = { version = "1.0", features = ["derive"] }` - Serialization framework
- `serde_json = "1.0"` - JSON serialization

## Language and Localization

The UI is entirely in Chinese (Simplified). All user-facing strings are hardcoded in Chinese within the source code.

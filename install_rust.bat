@echo off
echo ========================================
echo Rust 安装验证脚本
echo ========================================
echo.

echo 检查 Rust 是否已安装...
where rustc >nul 2>&1
if %errorlevel% neq 0 (
    echo [错误] Rust 未安装或未添加到 PATH
    echo.
    echo 请按照以下步骤安装 Rust:
    echo 1. 访问 https://rustup.rs/
    echo 2. 下载 rustup-init.exe
    echo 3. 运行安装程序并选择默认选项
    echo 4. 安装完成后重新打开命令行
    echo.
    pause
    exit /b 1
)

echo [成功] 检测到 Rust!
echo.

rustc --version
cargo --version
echo.

echo ========================================
echo Rust 安装成功! 现在可以运行项目了
echo ========================================
echo.
echo 运行以下命令启动应用:
echo    cd D:\Code\github\process\anime-tracker
echo    cargo run
echo.
pause

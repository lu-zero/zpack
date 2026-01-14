use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn get_cli_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("zpack-cli");
    path.push("target");
    path.push("debug");
    path.push("zpack");
    path
}

fn get_test_dir() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("target");
    path.push("test_files");
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn test_cli_help() {
    let cli = get_cli_path();
    if !cli.exists() {
        // Build the CLI first
        Command::new("cargo")
            .args(&["build", "--manifest-path", "zpack-cli/Cargo.toml"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .expect("Failed to build CLI");
    }

    let output = Command::new(&cli)
        .arg("--help")
        .output()
        .expect("Failed to execute CLI");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ZPACK"));
    assert!(stdout.contains("--output"));
    assert!(stdout.contains("--origin"));
}

#[test]
fn test_cli_compress_decompress_roundtrip() {
    let cli = get_cli_path();
    if !cli.exists() {
        Command::new("cargo")
            .args(&["build", "--manifest-path", "zpack-cli/Cargo.toml"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .expect("Failed to build CLI");
    }

    let test_dir = get_test_dir();
    let input_file = test_dir.join("test_input.bin");
    let compressed_file = test_dir.join("test_compressed.bin");
    let decompressed_file = test_dir.join("test_decompressed.bin");

    // Create test input
    let test_data = b"Hello, World! This is a test file for ZPACK compression.";
    fs::write(&input_file, test_data).unwrap();

    // Compress
    let output = Command::new(&cli)
        .args(&[
            "-o",
            compressed_file.to_str().unwrap(),
            "-O",
            "0x500",
            input_file.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to compress");

    assert!(output.status.success(), "Compression failed: {:?}", output);
    assert!(compressed_file.exists());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Encoded size"));
    assert!(stderr.contains("Packed ratio"));

    // Decompress
    let output = Command::new(&cli)
        .args(&[
            "-D",
            "-o",
            decompressed_file.to_str().unwrap(),
            compressed_file.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to decompress");

    assert!(output.status.success(), "Decompression failed: {:?}", output);
    assert!(decompressed_file.exists());

    // Verify roundtrip
    let decompressed_data = fs::read(&decompressed_file).unwrap();
    assert_eq!(test_data.as_slice(), decompressed_data.as_slice());

    // Cleanup
    fs::remove_file(&input_file).ok();
    fs::remove_file(&compressed_file).ok();
    fs::remove_file(&decompressed_file).ok();
}

#[test]
fn test_cli_payload_mode() {
    let cli = get_cli_path();
    if !cli.exists() {
        Command::new("cargo")
            .args(&["build", "--manifest-path", "zpack-cli/Cargo.toml"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .expect("Failed to build CLI");
    }

    let test_dir = get_test_dir();
    let input_file = test_dir.join("test_payload_input.bin");
    let payload_file = test_dir.join("test_payload.bin");
    let decoded_file = test_dir.join("test_payload_decoded.bin");

    // Create test input
    let test_data = b"Testing payload-only mode without the DOS stub.";
    fs::write(&input_file, test_data).unwrap();

    // Compress with payload flag
    let output = Command::new(&cli)
        .args(&[
            "-p",
            "-o",
            payload_file.to_str().unwrap(),
            input_file.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to compress");

    assert!(output.status.success());
    assert!(payload_file.exists());

    // Decompress with payload flag
    let output = Command::new(&cli)
        .args(&[
            "-D",
            "-p",
            "-o",
            decoded_file.to_str().unwrap(),
            payload_file.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to decompress");

    assert!(output.status.success());

    // Verify roundtrip
    let decoded_data = fs::read(&decoded_file).unwrap();
    assert_eq!(test_data.as_slice(), decoded_data.as_slice());

    // Cleanup
    fs::remove_file(&input_file).ok();
    fs::remove_file(&payload_file).ok();
    fs::remove_file(&decoded_file).ok();
}

#[test]
fn test_cli_different_origins() {
    let cli = get_cli_path();
    if !cli.exists() {
        Command::new("cargo")
            .args(&["build", "--manifest-path", "zpack-cli/Cargo.toml"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .expect("Failed to build CLI");
    }

    let test_dir = get_test_dir();

    for origin in &["0x100", "0x500", "0x1000", "0x1100"] {
        let input_file = test_dir.join(format!("test_origin_{}.bin", origin));
        let compressed_file = test_dir.join(format!("test_origin_{}_compressed.bin", origin));
        let decoded_file = test_dir.join(format!("test_origin_{}_decoded.bin", origin));

        let test_data = format!("Test data for origin {}", origin);
        fs::write(&input_file, &test_data).unwrap();

        // Compress
        let output = Command::new(&cli)
            .args(&[
                "-o",
                compressed_file.to_str().unwrap(),
                "-O",
                origin,
                input_file.to_str().unwrap(),
            ])
            .output()
            .expect("Failed to compress");

        assert!(output.status.success());

        // Decompress
        let output = Command::new(&cli)
            .args(&[
                "-D",
                "-o",
                decoded_file.to_str().unwrap(),
                compressed_file.to_str().unwrap(),
            ])
            .output()
            .expect("Failed to decompress");

        assert!(output.status.success());

        // Verify
        let decoded_data = fs::read(&decoded_file).unwrap();
        assert_eq!(test_data.as_bytes(), decoded_data.as_slice());

        // Cleanup
        fs::remove_file(&input_file).ok();
        fs::remove_file(&compressed_file).ok();
        fs::remove_file(&decoded_file).ok();
    }
}

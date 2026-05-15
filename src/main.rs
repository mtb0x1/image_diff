use clap::Parser;
use image::ImageReader;
use image_diff::{butteraugli, mse, mse_similarity, psnr, psnr_similarity};
use libc::{mmap, munmap, MAP_PRIVATE, PROT_READ};
use std::io::Cursor;
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::process;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    image_a: PathBuf,
    image_b: PathBuf,
    #[arg(long)]
    mse: bool,
    #[arg(long)]
    psnr: bool,
    #[arg(long)]
    butteraugli: bool,
    #[arg(long, default_value_t = 1.5)]
    hf_asymmetry: f32,
}

// Memory-mapped file handle using raw libc mmap.
// We use this instead of std::fs::read to let the kernel
// manage page-cache residency and avoid an extra copy
// through userspace buffers for large images.
struct MmapFile {
    ptr: *mut libc::c_void,
    len: usize,
}

impl MmapFile {
    fn open(path: &PathBuf) -> Result<Self, String> {
        let file = std::fs::File::open(path)
            .map_err(|e| format!("cannot open {}: {e}", path.display()))?;

        let len = file
            .metadata()
            .map_err(|e| format!("cannot get metadata for {}: {e}", path.display()))?
            .len() as usize;

        if len == 0 {
            return Err(format!("{} is empty", path.display()));
        }

        let ptr = unsafe {
            mmap(
                std::ptr::null_mut(),
                len,
                PROT_READ,
                MAP_PRIVATE,
                file.as_raw_fd(),
                0,
            )
        };

        if ptr == libc::MAP_FAILED {
            return Err(format!(
                "cannot mmap {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }

        Ok(MmapFile { ptr, len })
    }

    fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr as *const u8, self.len) }
    }
}

impl Drop for MmapFile {
    fn drop(&mut self) {
        unsafe {
            munmap(self.ptr, self.len);
        }
    }
}

fn load_pixels(path: &PathBuf) -> Result<(Vec<u8>, usize, usize), String> {
    let mmap = MmapFile::open(path)?;
    let img = ImageReader::new(Cursor::new(mmap.as_slice()))
        .with_guessed_format()
        .map_err(|e| format!("cannot determine format for {}: {e}", path.display()))?
        .decode()
        .map_err(|e| format!("cannot decode {}: {e}", path.display()))?;

    let width = img.width() as usize;
    let height = img.height() as usize;
    Ok((img.into_rgba8().into_raw(), width, height))
}

fn main() {
    let cli = Cli::parse();

    if !cli.mse && !cli.psnr && !cli.butteraugli {
        eprintln!("error: specify at least one of --mse, --psnr, or --butteraugli");
        process::exit(1);
    }

    let (pixels_a, width_a, height_a) = load_pixels(&cli.image_a).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    let (pixels_b, _width_b, _height_b) = load_pixels(&cli.image_b).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        process::exit(1);
    });

    if cli.mse {
        match mse(&pixels_a, &pixels_b) {
            Ok(v) => {
                let sim = mse_similarity(v);
                println!("MSE  = {:.6} (similarity: {:.4})", v, sim);
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
    }

    if cli.psnr {
        match psnr(&pixels_a, &pixels_b) {
            Ok(v) if v.is_infinite() => {
                println!("PSNR = ∞  (similarity: 1.0000) (identical images)")
            }
            Ok(v) => {
                let sim = psnr_similarity(v);
                println!("PSNR = {:.4} dB (similarity: {:.4})", v, sim);
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
    }

    if cli.butteraugli {
        match butteraugli(&pixels_a, &pixels_b, width_a, height_a, cli.hf_asymmetry) {
            Ok((diffvalue, fuzzy)) => {
                println!("Butteraugli = {:.9} (fuzzy class: {:.4})", diffvalue, fuzzy);
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        }
    }
}

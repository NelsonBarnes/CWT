mod wavelets;
mod scales;
mod kernel;
mod conv;

use wavelets::{Morlet, Wavelet};
use scales::log_scales;
use kernel::wavelet_kernel;

fn main() {
    let sample_rate = 96000.0;
    let dt = 1.0 / sample_rate;
    let ts = 8.0; // Time support multiplier
    let morlet = Morlet::new(6.0);
    
    // Generate logarithmic frequencies
    println!("\nLogarithmic scale generation:");
    let scales = log_scales(19.4454, 9550.0, 48, morlet.center_freq());
    println!("  Number of scales: {:?}", scales.len());
    
    let kernel = wavelet_kernel(&morlet, scales[416], dt, ts);
    println!("  Target frequency: {} Hz", morlet.center_freq() / scales[416]);
    println!("  Sample rate: {} Hz", sample_rate);
    println!("  Time support: {}", ts);
    println!("  Kernel length: {} samples", kernel.len());
    println!("  Kernel duration: {:.4} seconds", kernel.len() as f64 * dt);
    println!("  Center sample magnitude: {:.6}", kernel[kernel.len()/2].norm());
}

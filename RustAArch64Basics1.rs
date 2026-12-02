// ।। ॐ नमः शिवाय ।। \\
// @date 30th October, 2026

// Only compile this block if target architecture is aarch64
#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

use std::hint::black_box;
use std::time::Instant;

pub fn aarch64_vector_add(a: &[f32; 4], b: &[f32; 4]) -> ([f32; 4], bool) {
  #[cfg(target_arch = "aarch64")]
  {
    unsafe {
      // 1. Load data from standard arrays into 128-bit NEON registers
      let va = vld1q_f32(a.as_ptr());
      let vb = vld1q_f32(b.as_ptr());

      // 2. Perform parallel addition across all 4 lanes simultaneously
      let vres = vaddq_f32(va, vb);

      // 3. Store the result back into a standard Rust array
      let mut result = [0.0; 4];
      vst1q_f32(result.as_mut_ptr(), vres);
            
      (result, true)
    }
  }

  // Fallback if someone compiles this code on a non-ARM machine
  #[cfg(not(target_arch = "aarch64"))]
  {
    ([a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]], false)
  }
}

fn run_multiplication_benchmark(a: [f32; 4], b: [f32; 4], times: u128) {
  // << aarch64 block >> \\
  #[cfg(target_arch = "aarch64")]
  {
    // << SIMD benchmark >> \\
    unsafe {
      let mut simd_result: [f32; 4] = [0.0; 4];
      let simd_start = Instant::now();
      for _ in 0..times {
        // << load data into standard 128-bit ARM64 NEON registers >> \\
        let va = vld1q_f32(black_box(a).as_ptr());
        let vb = vld1q_f32(black_box(b).as_ptr());

        // << perform parallel multiplication across 4 lanes simultaneously >> \\
        let vres = vmulq_f32(va, vb);

        // << store result back into standard Rust array >> \\
        vst1q_f32(simd_result.as_mut_ptr(), vres);
        }
      let simd_average_time = simd_start.elapsed().as_nanos() / times;
      println!("ARM64 NEON Results:");
      println!("Resultant: {:?}.", simd_result);
      println!("Average time across {} runs: {}ns.", times, simd_average_time);      
    }

    // << standard Rust benchmark >> \\
    let mut rust_result: [f32; 4] = [0.0; 4];
    let rust_start = Instant::now();
    for _ in 0..times {
      let va = black_box(a);
      let vb = black_box(b);
      for i in 0..4 {
        rust_result[i as usize] = black_box(va[i as usize]) * black_box(vb[i as usize]);
      }
    }
    let rust_average_time = rust_start.elapsed().as_nanos() / times;
    println!("Standard Rust Results:");
    println!("Resultant: {:?}.", rust_result);
    println!("Average time across {} runs: {}ns.", times, rust_average_time);
  }

  // << if not aarch64 >> \\
  #[cfg(not(target_arch = "aarch64"))]
  {
    println!("Not ARM64! So I do nothing! This is hobby learning project anyway! My device is android - Redmi 15 5G - ARM64 Haha 😎😎");
  }
}

fn run_heavy_multiplication_benchmark<const N: usize>(a: [f32; N], b: [f32; N], times: u128) {
  // << check >> \\
  const {
    assert!(N % 4 == 0, "Array size N must be a multiple of 4 for SIMD NEON implementation.");
  }
  let simd_size: usize = N / 4;
  
  // << aarch64 block >> \\
  #[cfg(target_arch = "aarch64")]
  {
    // << SIMD benchmark >> \\
    unsafe {
      let mut simd_result: [f32; N] = [0.0; N];
      let simd_start = Instant::now();
      for _ in 0..times {
        for k in 0..simd_size {
          let offset = 4 * k;
          // << load register >> \\
          let va = vld1q_f32(a[offset..offset + 4].as_ptr());
          let vb = vld1q_f32(b[offset..offset + 4].as_ptr());

          // << multiply >> \\
          let vres = vmulq_f32(va, vb);

          // << store back into Rust >> \\
          vst1q_f32(black_box(simd_result[offset..offset + 4].as_mut_ptr()), vres);
        }
      }
      let simd_average_time = simd_start.elapsed().as_nanos() / times;
      println!("ARM64 NEON Results:");
      println!("Resultant: {:?}.", simd_result);
      println!("Average time across {} runs: {}ns.", times, simd_average_time);      
    }

    // << standard Rust benchmark >> \\
    let mut rust_result: [f32; N] = [0.0; N];
    let rust_start = Instant::now();
    for _ in 0..times {
      let va = black_box(a);
      let vb = black_box(b);
      for i in 0..N {
        rust_result[i] = black_box(va[i]) * black_box(vb[i]);
      }
    }
    let rust_average_time = rust_start.elapsed().as_nanos() / times;
    println!("Standard Rust Results:");
    println!("Resultant: {:?}.", rust_result);
    println!("Average time across {} runs: {}ns.", times, rust_average_time);
  }

  // << if not aarch64 >> \\
  #[cfg(not(target_arch = "aarch64"))]
  {
    println!("Not ARM64! So I do nothing! This is hobby learning project anyway! My device is android - Redmi 15 5G - ARM64 Haha 😎😎");
  }
}

fn main() {
  let a = [1.0, 2.0, 3.0, 4.0];
  let b = [10.0, 20.0, 30.0, 40.0];

  let (res, is_arm64) = aarch64_vector_add(&a, &b);
  println!("ARM NEON Result: {:?}", res);
  println!("Was ARM64 NEON used: {:?}", is_arm64);

  run_multiplication_benchmark(a, b, 100);
  run_multiplication_benchmark(a, b, 10000);

  let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
  let n = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0];
  
  run_heavy_multiplication_benchmark::<4>(a, b, 100);
  run_heavy_multiplication_benchmark::<4>(a, b, 10000);
  
  run_heavy_multiplication_benchmark::<12>(m, m, 100);
  run_heavy_multiplication_benchmark::<12>(m, m, 10000);
  
  run_heavy_multiplication_benchmark::<16>(n, n, 100);
  run_heavy_multiplication_benchmark::<16>(n, n, 10000);
}

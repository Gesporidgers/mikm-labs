use std::{f64::consts::PI};

use csv::WriterBuilder;

fn phi(xi: f64) -> f64{
    return 0.;
    // если phi != 0
    // return 0.1 * (PI * xi).sin();
}

fn serialize_row(row: Vec<f64>, h: f64, name: &str) {
    let mut wtr = WriterBuilder::new()
                  .has_headers(false)
                  .from_path(name).unwrap();
    let mut ind = 0.;
    for i in row {
        let _ = wtr.serialize((ind,i));
        let _ = wtr.flush();
        ind += h;
    }
}

fn main() {
    const A: f64 = 0.5;
    const T: f64 = 2.;
    const N: usize = 100;
    const R: f64 = 0.5;
    const BORDER: bool = false;

    const M: usize = ((A * T * N as f64) / R).ceil() as usize;
    let mut u: Vec<Vec<f64>> = vec![vec![0.;N+1]; M+1];

    let h = 1. / N as f64;
    let tau = T / M as f64;

    for i in 1..N {
        let xi: f64 = h * i as f64;
        u[0][i] = 0.2 * (1. - xi) * (PI * xi).sin();
    }

    for i in 1..N {
        let xi: f64 = h * i as f64;
        u[1][i] = u[0][i] + tau * phi(xi) + A*A * tau*tau / (2. * h*h) * (u[0][i + 1] - 2. * u[0][i] + u[0][i - 1]);
    }

    for n in 1..M {
        for i in 1..N {
            u[n+1][i] = 2. * u[n][i] - u[n-1][i] + A*A * tau*tau / (h*h) * (u[n][i + 1] - 2. * u[n][i] + u[n][i - 1]);
        }
    }

    if BORDER {
        for n in 0..M+1 {
            u[n][0] = phi(n as f64 * tau);
            u[n][N] = phi(n as f64 * tau);
        }
    }

    serialize_row(u[0].clone(), h, "out1.csv");
    serialize_row(u[M / 4].clone(), h, "out2.csv");
    serialize_row(u[M / 2].clone(), h, "out3.csv");
    serialize_row(u[M / 4 * 3].clone(), h, "out4.csv");
    serialize_row(u[M].clone(), h, "out5.csv");

}
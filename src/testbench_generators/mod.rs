use std::fs;

use crate::{hash_functions::HashFunctions, sets::{Len, NewEmpty, Zn}};

pub fn create_ntt_testbench() {
    let mut ntt_file = String::new();

    for row in 0..100 {
        let f = Zn::<3329, 256>::new_random();
        let f_hat = HashFunctions::ntt(&f);

        for i in 0..(f.len() - 1) {
            ntt_file += &format!("{}, ", f[i]);
        }
        ntt_file += &format!("{}; ", f[f.len() - 1]);

        for i in 0..(f_hat.len() - 1) {
            ntt_file += &format!("{}, ", f_hat[i]);
        }
        ntt_file += &format!("{}\n", f_hat[f_hat.len() - 1]);
    }

    let _ = fs::write("ntt.txt", ntt_file);
}

pub fn create_ntt_inv_testbench() {
    let mut ntt_inv_file = String::new();

    for row in 0..100 {
        let f = Zn::<3329, 256>::new_random();
        let f_hat = HashFunctions::ntt(&f);

        for i in 0..(f_hat.len() - 1) {
            ntt_inv_file += &format!("{}, ", f_hat[i]);
        }
        ntt_inv_file += &format!("{};", f_hat[f_hat.len() - 1]);

        for i in 0..(f.len() - 1) {
            ntt_inv_file += &format!("{}, ", f[i]);
        }
        ntt_inv_file += &format!("{}\n ", f[f.len() - 1]);
    }

    let _ = fs::write("ntt_inv.txt", ntt_inv_file);
}

pub fn create_multiply_ntts_testbench() {
    let mut multiply_ntts_file = String::new();

    for row in 0..100 {
        let a = Zn::<3329, 256>::new_random();
        let b = Zn::<3329, 256>::new_random();
        let a_hat = HashFunctions::ntt(&a);
        let b_hat = HashFunctions::ntt(&b);
        let c_hat = a_hat * b_hat;

        for i in 0..(a_hat.len() - 1) {
            multiply_ntts_file += &format!("{}, ", a_hat[i]);
        }
        multiply_ntts_file += &format!("{};", a_hat[a_hat.len() - 1]);

        for i in 0..(b_hat.len() - 1) {
            multiply_ntts_file += &format!("{}, ", b_hat[i]);
        }
        multiply_ntts_file += &format!("{};", b_hat[b_hat.len() - 1]);

        for i in 0..(c_hat.len() - 1) {
            multiply_ntts_file += &format!("{}, ", c_hat[i]);
        }
        multiply_ntts_file += &format!("{}\n ", c_hat[c_hat.len() - 1]);
    }

    let _ = fs::write("multiply_ntts.txt", multiply_ntts_file);
}

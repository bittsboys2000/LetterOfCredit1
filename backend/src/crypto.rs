use aes::Aes256;
use cbc::{Encryptor, Decryptor};
use cipher::{BlockEncryptMut, BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
use rand::{Rng, thread_rng};
use std::env;
use hex;

//Advanced Encryption Standard
type Aes256CbcEnc = Encryptor<Aes256>;
type Aes256CbcDec = Decryptor<Aes256>;


//Encrypting the file
pub fn encrypt_buffer(data: &[u8]) -> (Vec<u8>, String) {
    let key_str = env::var("ENCRYPTION_KEY").expect("ENCRYPTION_KEY must be set");
    let key = key_str.as_bytes();
    
    let mut iv = [0u8; 16];
    thread_rng().fill(&mut iv);
    
    let iv_hex = hex::encode(iv);

    let encryptor = Aes256CbcEnc::new_from_slices(key, &iv).expect("Invalid key or IV length");
    let ciphertext = encryptor.encrypt_padded_vec_mut::<Pkcs7>(data);

    (ciphertext, iv_hex)
}

//Decrypting the file
pub fn decrypt_buffer(data: &[u8], iv_hex: &str) -> Vec<u8> {
    let key_str = env::var("ENCRYPTION_KEY").expect("ENCRYPTION_KEY must be set");
    let key = key_str.as_bytes();
    let iv = hex::decode(iv_hex).expect("Invalid hex IV");

    let decryptor = Aes256CbcDec::new_from_slices(key, &iv).expect("Invalid key or IV length");
    let plaintext = decryptor.decrypt_padded_vec_mut::<Pkcs7>(data).expect("Decryption failed");

    plaintext
}

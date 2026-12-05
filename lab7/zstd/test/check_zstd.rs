use rand::prelude::*;

#[test]

fn check_own(){
    let mut data = vec![0u8; 1024];
    rand::rng().fill_bytes(&mut data);

    let bound = unsafe { zstd_sys::ZSTD_compressBound(data.len()) };
    let mut compressed = vec![0u8; bound];

    let mut decompress = vec![0u8; 1024];

    let result = unsafe {
            zstd_sys::ZSTD_compress(
                compressed.as_mut_ptr().cast(),
                compressed.len(),
                data.as_ptr().cast(),
                data.len(),
                3, // compression level
            )
        };


    if unsafe { zstd_sys::ZSTD_isError(result) } != 0 {
        panic!("ZSTD_compress failed");
    }

    compressed.truncate(result); //result is how many compressed bytes ZSTD_compress writes, so take it away to get just the compressed data

    let decom_res = unsafe{
        zstd_sys::ZSTD_decompress(
            decompress.as_mut_ptr().cast(),
            decompress.len(),
            compressed.as_ptr().cast(),
            compressed.len(),
        )
    };

    if unsafe { zstd_sys::ZSTD_isError(decom_res) } != 0 {
        panic!("ZSTD_decompress failed");
    }

    assert_eq!(decompress, data);
}
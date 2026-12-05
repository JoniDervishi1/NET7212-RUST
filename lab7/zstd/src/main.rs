use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZstdError{
    #[error("Size of dst too small")]
    DstTooSmall(usize),
    #[error("ZSTD_compress failed")]
    CompressFailed(usize),
    #[error("ZSTD_decompress failed")]
    DeCompressFailed(usize),
}

pub fn compress_buffer(src: &[u8], dst: &mut [u8], level: i32) -> Result<usize, ZstdError> {
    let bound = unsafe { zstd_sys::ZSTD_compressBound(src.len()) };

    if (dst.len() < bound){
        return Err(ZstdError::DstTooSmall(dst.len()));
    }

    let result = unsafe {
        zstd_sys::ZSTD_compress(
            dst.as_mut_ptr().cast(),
            dst.len(),
            src.as_ptr().cast(),
            src.len(),
            level, // compression level
        )
    };

    if unsafe { zstd_sys::ZSTD_isError(result) } != 0 {
        return Err(ZstdError::CompressFailed(result));
    }

    Ok(result)
}

pub fn decompress_buffer(src: &[u8], dst: &mut [u8]) -> Result<usize, ZstdError> {
    let result = unsafe{
        zstd_sys::ZSTD_decompress(
            dst.as_mut_ptr().cast(),
            dst.len(),
            src.as_ptr().cast(),
            src.len(),
        )
    };

    if unsafe { zstd_sys::ZSTD_isError(result) } != 0 {
        return Err(ZstdError::DeCompressFailed(result));
    }

    Ok(result)
}

pub fn max_compressed_size(size: usize) -> usize {
    unsafe { zstd_sys::ZSTD_compressBound(src.len()) }
}

pub fn decompressed_size(src: &[u8]) -> Result<usize, ZstdError> {
    unsafe { zstd_sys::ZSTD_getFrameContentSize(src.len()) }
}
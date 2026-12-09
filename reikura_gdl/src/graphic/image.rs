use anyhow::{Result, anyhow, bail};

use crate::graphic::{BlitParam, color};

pub const MAX_IMAGE: usize = 128;

pub struct Image<B = Vec<u32>> {
    pub width: u32,
    pub height: u32,
    pub(crate) buffer: B,
}

impl<B> Image<B> {
    pub fn region(&self) -> BlitParam {
        BlitParam::new(0, 0, self.width as i32, self.height as i32)
    }
}

impl Image {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            buffer: vec![color::BLACK; width as usize * height as usize],
        }
    }

    pub fn from_bytes(width: u32, height: u32, bytes: &[u8]) -> Result<Self> {
        if bytes.len() != width as usize * height as usize * size_of::<u32>() {
            bail!("invalid bytes length");
        }

        Ok(Self {
            width,
            height,
            buffer: unsafe {
                let ptr = bytes.as_ptr().cast::<u32>();
                let len = bytes.len() / size_of::<u32>();
                std::slice::from_raw_parts(ptr, len).to_vec()
            },
        })
    }
}

impl<P: AsRef<[u32]> + AsMut<[u32]>> Image<P> {
    pub fn from_buffer(width: u32, height: u32, buffer: P) -> Result<Self> {
        if buffer.as_ref().len() != width as usize * height as usize {
            bail!("invalid buffer length");
        }

        Ok(Self {
            width,
            height,
            buffer,
        })
    }
}

impl<P: AsMut<[u32]>> Image<P> {
    #[inline]
    pub fn clear(&mut self, color: u32) {
        self.buffer.as_mut().fill(color);
    }
}

pub struct ImageRegistry {
    pub main: Option<u8>,
    images: [Option<Image>; MAX_IMAGE],
}

impl ImageRegistry {
    pub fn new() -> Self {
        Self {
            main: None,
            images: std::array::from_fn(|_| None),
        }
    }

    #[inline]
    pub fn unset_main(&mut self) {
        self.main = None;
    }

    #[inline]
    pub fn set_main(&mut self, id: u8) {
        self.main = Some(id % MAX_IMAGE as u8);
    }

    #[inline]
    pub fn get_ref(&self, id: Option<u8>) -> Result<&Image> {
        let id = id
            .or(self.main)
            .map(|id| id as usize % MAX_IMAGE)
            .ok_or_else(|| anyhow!("main image is unset"))?;

        self.images[id]
            .as_ref()
            .ok_or_else(|| anyhow!("failed to get image: {id}"))
    }

    #[inline]
    pub fn get_mut(&mut self, id: Option<u8>) -> Result<&mut Image> {
        let id = id
            .or(self.main)
            .map(|id| id as usize % MAX_IMAGE)
            .ok_or_else(|| anyhow!("main image is unset"))?;

        self.images[id]
            .as_mut()
            .ok_or_else(|| anyhow!("failed to get image: {id}"))
    }

    #[inline]
    pub fn set(&mut self, id: u8, width: u32, height: u32, data: Option<&[u8]>) -> Result<()> {
        let image = match data {
            Some(bytes) => Image::from_bytes(width, height, bytes)?,
            None => Image::new(width, height),
        };

        self.images[id as usize % MAX_IMAGE] = Some(image);

        Ok(())
    }

    #[inline]
    pub fn get_pair(&mut self, src_id: u8, dst_id: Option<u8>) -> Result<(&mut Image, &mut Image)> {
        let dst_id = dst_id
            .or(self.main)
            .ok_or_else(|| anyhow!("main image is unset"))?;

        let pair = [src_id as usize % MAX_IMAGE, dst_id as usize % MAX_IMAGE];

        match self.images.get_disjoint_mut(pair) {
            Ok([Some(src), Some(dst)]) => Ok((src, dst)),
            _ => bail!("failed to get image pair: {} & {}", pair[0], pair[1]),
        }
    }
}

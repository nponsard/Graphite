use crate::tiff::file::TiffRead;
use crate::tiff::tags::{BitsPerSample, BlackLevel, CfaPattern, CfaPatternDim, Compression, ImageLength, ImageWidth, RowsPerStrip, StripByteCounts, StripOffsets, Tag, WhiteBalanceRggbLevels};
use crate::tiff::values::CompressionValue;
use crate::tiff::{Ifd, TiffError};
use crate::{Image, OrientationValue, RawImage, SubtractBlack};
use image::ImageDecoder;
use rawkit_proc_macros::Tag;
use std::io::{BufReader, Read, Seek};

#[allow(dead_code)]
#[derive(Tag)]
struct ArwUncompressedIfd {
	image_width: ImageWidth,
	image_height: ImageLength,
	rows_per_strip: RowsPerStrip,
	bits_per_sample: BitsPerSample,
	compression: Compression,
	black_level: BlackLevel,
	cfa_pattern: CfaPattern,
	cfa_pattern_dim: CfaPatternDim,
	strip_offsets: StripOffsets,
	strip_byte_counts: StripByteCounts,
	white_balance_levels: Option<WhiteBalanceRggbLevels>,
}

pub fn decode<R: Read + Seek>(ifd: Ifd, file: &mut TiffRead<R>) -> RawImage {
	let ifd = ifd.get_value::<ArwUncompressedIfd, _>(file).unwrap();

	let image_width: usize = ifd.image_width.try_into().unwrap();
	let image_height: usize = ifd.image_height.try_into().unwrap();
	let rows_per_strip: usize = ifd.rows_per_strip.try_into().unwrap();
	let bits_per_sample: usize = ifd.bits_per_sample.into();
	let [cfa_pattern_width, cfa_pattern_height] = ifd.cfa_pattern_dim;
	// assert!(cfa_pattern_width == 2 && cfa_pattern_height == 2);

	let mut image: Vec<u16> = Vec::with_capacity(image_height * image_width);

	// From MIT-licensed image-tiff: https://github.com/image-rs/image-tiff/blob/3302936b08e2260d4c66f40f51170efbb1fded4c/src/decoder/image.rs#L752-L791

	let compressed_length = ifd.strip_byte_counts.get(0).unwrap();
	file.seek_from_start(ifd.strip_offsets[0]).unwrap();

	let mut jpeg_reader = file.take((*compressed_length).into());

	let mut jpeg_data = Vec::new();
	jpeg_reader.read_to_end(&mut jpeg_data).unwrap();

	let mut decoder = zune_jpeg::JpegDecoder::new(zune_jpeg::zune_core::bytestream::ZCursor::new(jpeg_data));
	let mut options: zune_jpeg::zune_core::options::DecoderOptions = Default::default();

	// Disable color conversion by setting the output colorspace to the input
	// colorspace.
	decoder.decode_headers().unwrap();
	if let Some(colorspace) = decoder.input_colorspace() {
		log::info!("colorspace: {:?}", colorspace);
		options = options.jpeg_set_out_colorspace(colorspace);
	}

	decoder.set_options(options);
	let data = decoder.decode().unwrap();

	// let mut decoder = jpeg_decoder::Decoder::new(BufReader::new(file));
	// let pixels = decoder.decode().expect("failed to decode image");
	// let metadata = decoder.info().unwrap();

	log::info!("metadata: {:?}", metadata);

	for chunk in pixels.chunks(2) {
		image.push(u16::from_ne_bytes([chunk[0], chunk[1]]));
	}

	RawImage {
		data: image,
		width: image_width,
		height: image_height,
		cfa_pattern: ifd.cfa_pattern.try_into().unwrap(),
		maximum: if bits_per_sample == 16 { u16::MAX } else { (1 << bits_per_sample) - 1 },
		black: SubtractBlack::CfaGrid(ifd.black_level),
		orientation: OrientationValue::Horizontal,
		camera_model: None,
		camera_white_balance: ifd.white_balance_levels.map(|arr| arr.map(|x| x as f64)),
		white_balance: None,
		camera_to_rgb: None,
	}
}

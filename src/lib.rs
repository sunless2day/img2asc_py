use pyo3::prelude::*;

pyo3::create_exception!(
    img2asc,
    ImageError,
    pyo3::exceptions::PyException,
    "base exception o algo"
);

pyo3::create_exception!(
    img2asc,
    FileFormatError,
    ImageError,
    "when the file format isn't supported or known"
);

pyo3::create_exception!(
    img2asc,
    CorruptDataError,
    ImageError,
    "data the decoding library couldn't even figure out"
);

pyo3::create_exception!(
    img2asc,
    LimitError,
    ImageError,
    "the input file was simply too large"
);

fn to_pyerr(e: img2asc::ImageError) -> PyErr {
    use img2asc::ImageError as E;
    match e {
        E::IoError(e) if matches!(e.kind(), std::io::ErrorKind::UnexpectedEof) => {
            CorruptDataError::new_err(e.to_string())
        }
        E::IoError(e) => e.into(),
        E::Unsupported(_) => FileFormatError::new_err(e.to_string()),
        E::Decoding(_) => CorruptDataError::new_err(e.to_string()),
        E::Limits(_) => LimitError::new_err(e.to_string()),
        E::Parameter(_) | E::Encoding(_) => ImageError::new_err(e.to_string()),
    }
}

#[pymodule(name = "img2asc")]
mod img2asc_rs {
    use pyo3::{exceptions::PyValueError, prelude::*};

    use crate::to_pyerr;

    #[pymodule_export]
    use super::{CorruptDataError, FileFormatError, ImageError, LimitError};

    #[pymodule_export]
    const CHAR_ASPECT: f64 = img2asc::CHAR_ASPECT;

    #[pymodule_export]
    const RAMP: &[char] = img2asc::RAMP;

    #[pyclass(frozen)]
    struct GrayImage(image::GrayImage);

    #[pyfunction]
    #[pyo3(signature = (path, width, char_aspect = CHAR_ASPECT))]
    fn load(path: String, width: u32, char_aspect: f64) -> PyResult<GrayImage> {
        img2asc::load(&path, width, char_aspect)
            .map(|img| GrayImage(img))
            .map_err(|e| to_pyerr(e))
    }

    #[pyfunction]
    #[pyo3(signature = (img, ramp = RAMP.iter().collect::<String>()))]
    fn pixels_to_string(img: &GrayImage, ramp: String) -> PyResult<String> {
        if ramp.is_empty() {
            return Err(PyValueError::new_err("ramp can't be empty"));
        }

        Ok(img2asc::pixels_to_string(
            &img.0,
            &ramp.chars().collect::<Vec<char>>(),
        ))
    }

    #[pyfunction]
    #[pyo3(signature = (path, width, char_aspect = CHAR_ASPECT, ramp = RAMP.iter().collect::<String>()))]
    fn image_to_ascii(
        path: String,
        width: u32,
        char_aspect: f64,
        ramp: String,
    ) -> PyResult<String> {
        if ramp.is_empty() {
            return Err(PyValueError::new_err("ramp can't be empty"));
        }

        img2asc::image_to_ascii(
            &path,
            width,
            char_aspect,
            &ramp.chars().collect::<Vec<char>>(),
        )
        .map_err(|e| to_pyerr(e))
    }
}

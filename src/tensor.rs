use crate::error::MXError;

pub struct Tensor {
    shape: Vec<usize>,
    data: Vec<f64>,
}

impl Tensor {
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }
    pub fn data(&self) -> &[f64] {
        &self.data
    }
}

pub fn ten_new(shape: Vec<usize>, data: Vec<f64>) -> Result<Tensor, MXError> {
    let mut acc: usize = 1;
    for i in 0..shape.len() {
        acc = acc.checked_mul(shape[i]).ok_or(MXError::OverFlow)?;
    }
    if acc != data.len() {
        return Err(MXError::InvalidElementCount);
    }
    let ten = Tensor { shape, data };
    Ok(ten)
}

pub fn ten_stride(shape: &[usize]) -> Result<Vec<usize>, MXError> {
    let mut acc: usize = 1;
    let mut stride_data: Vec<usize> = vec![0; shape.len()];
    for i in (0..shape.len()).rev() {
        stride_data[i] = acc;
        acc = shape[i].checked_mul(acc).ok_or(MXError::OverFlow)?;
    }
    Ok(stride_data)
}

fn ten_ix(shape: &[usize], cord: &[usize]) -> Result<usize, MXError> {
    let mut acc: usize = 0;
    if shape.len() != cord.len() {
        return Err(MXError::InvalidDimension);
    }
    for i in 0..shape.len() {
        if cord[i] >= shape[i] {
            return Err(MXError::InvalidData);
        }
    }
    let stride = ten_stride(shape)?;
    for i in 0..shape.len() {
        let cords = cord[i].checked_mul(stride[i]).ok_or(MXError::OverFlow)?;
        acc = acc.checked_add(cords).ok_or(MXError::OverFlow)?;
    }
    Ok(acc)
}

pub fn ten_get(tensor: &Tensor, cord: &[usize]) -> Result<f64, MXError> {
    let ix = ten_ix(&tensor.shape, cord)?;
    let nums = tensor.data[ix];
    Ok(nums)
}

pub fn ten_set(tensor: &mut Tensor, cord: &[usize], value: f64) -> Result<(), MXError> {
    let ix = ten_ix(&tensor.shape, cord)?; // position or cords of element
    tensor.data[ix] = value; // passes value to the tensor
    Ok(())
}

pub fn ten_add(ten_a: &Tensor, ten_b: &Tensor) -> Result<Tensor, MXError> {
    if ten_a.shape != ten_b.shape {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(ten_a.data.len());
    for i in 0..ten_a.data.len() {
        let sum = ten_a.data[i] + ten_b.data[i];
        nums_c.push(sum);
    }
    let ten_c = Tensor {
        shape: ten_a.shape.clone(),
        data: nums_c,
    };
    Ok(ten_c)
}

pub fn ten_sub(ten_a: &Tensor, ten_b: &Tensor) -> Result<Tensor, MXError> {
    if ten_a.shape != ten_b.shape {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(ten_a.data.len());
    for i in 0..ten_a.data.len() {
        let diff = ten_a.data[i] - ten_b.data[i];
        nums_c.push(diff);
    }
    let ten_c = Tensor {
        shape: ten_a.shape.clone(),
        data: nums_c,
    };
    Ok(ten_c)
}

pub fn ten_mul(ten_a: &Tensor, ten_b: &Tensor) -> Result<Tensor, MXError> {
    if ten_a.shape != ten_b.shape {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(ten_a.data.len());
    for i in 0..ten_a.data.len() {
        let product = ten_a.data[i] * ten_b.data[i];
        nums_c.push(product);
    }
    let ten_c = Tensor {
        shape: ten_a.shape.clone(),
        data: nums_c,
    };
    Ok(ten_c)
}

pub fn ten_div(ten_a: &Tensor, ten_b: &Tensor) -> Result<Tensor, MXError> {
    if ten_a.shape != ten_b.shape {
        return Err(MXError::InvalidDimension);
    }
    let mut nums_c: Vec<f64> = Vec::with_capacity(ten_a.data.len());
    for i in 0..ten_a.data.len() {
        if ten_b.data[i] == 0.0 {
            return Err(MXError::InvalidOpt);
        }
        let quotient = ten_a.data[i] / ten_b.data[i];
        nums_c.push(quotient);
    }
    let ten_c = Tensor {
        shape: ten_a.shape.clone(),
        data: nums_c,
    };
    Ok(ten_c)
}

pub fn ten_shape(tensor: &Tensor, new_shape: &[usize]) -> Result<Tensor, MXError> {
    ten_new(new_shape.to_vec(), tensor.data.clone())
}

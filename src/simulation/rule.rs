use crate::simulation::{matrix::Matrix, simulation::DataType};

#[derive(Debug, Clone)]
pub enum Rule {
    Attraction {
        src_field: usize,
        dst_field: usize,
        strength: DataType,
    },
    Convolution {
        dst_field: usize,
        kernel: Vec<Matrix<DataType>>,
    },
    Integral {
        src_field: usize,
        dst_field: usize,
        strength: DataType,
    },
    Derivative {
        src_field: usize,
        dst_field: usize,
        strength: DataType,
    }
}

impl std::fmt::Display for Rule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Rule::Attraction { src_field, dst_field, strength } => {
                write!(f, "Attraction: field {} -> field {}, strength {}", src_field, dst_field, strength)
            },
            Rule::Convolution { dst_field, kernel } => {
                write!(f, "Convolution: field {}, kernel size {}x{}", dst_field, kernel[0].rows, kernel[0].cols)
            },
            Rule::Integral { src_field, dst_field, strength } => {
                write!(f, "Integral: field {} -> field {}, strength {}", src_field, dst_field, strength)
            },
            Rule::Derivative { src_field, dst_field, strength } => {
                write!(f, "Derivative: field {} -> field {}, strength {}", src_field, dst_field, strength)
            },
        }
    }
}
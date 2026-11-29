pub mod prelude {
    pub use crate::hello_protolyth;
}

#[allow(unused_imports)]
pub(crate) mod internal_prelude {
    pub use eyre::Result;
    pub use tracing::{debug, error, info, instrument, trace, warn};
}

#[allow(unused_imports)]
use internal_prelude::*;

pub fn hello_protolyth() {
    println!("Let's roll!")
}

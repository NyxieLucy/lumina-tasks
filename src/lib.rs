//just an antena for import of other folders and modules

pub mod error{
    include!("error.rs");
}
pub mod models{
    include!("models/mod.rs");
}
pub mod db{
    include!("db/mod.rs");
}
pub mod handlers {
    include!("handlers/mod.rs");
}

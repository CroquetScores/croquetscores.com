//! The site as it is served: the server that puts it together and its routes, which website a
//! request is for, what a failed request is answered with, the site's own files, the database
//! turned off for maintenance, and what a try website offers before the site does.

pub mod admin_page;
pub mod advantage_golf_croquet;
pub mod assets;
pub mod errors;
pub mod maintenance;
pub mod server;
pub mod site;

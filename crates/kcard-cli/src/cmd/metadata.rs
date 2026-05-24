use anyhow::Result;

use crate::client::Client;
use crate::output::{self, Format};

pub fn projects(client: &Client, fmt: Format) -> Result<()> {
    let v = crate::client::wrap(client.list_projects())?;
    output::print_strings(&v, fmt)
}

pub fn categories(client: &Client, fmt: Format) -> Result<()> {
    let v = crate::client::wrap(client.list_categories())?;
    output::print_strings(&v, fmt)
}

pub fn tags(client: &Client, fmt: Format) -> Result<()> {
    let v = crate::client::wrap(client.list_tags())?;
    output::print_strings(&v, fmt)
}

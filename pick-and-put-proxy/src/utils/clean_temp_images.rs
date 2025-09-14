use feox_db::Table;

use crate::{PnpError, database::ImageEntry};

pub fn clean_temp_images() -> Result<(), PnpError> {
  let table = Table::<ImageEntry>::new();
  let mut count = 0;

  for entry in table.iter() {
    let image = entry.unarchived()?;
    if image.temp {
      table.delete_one(entry.key)?;
      count += 1
    }
  }

  log::info!("{count} temp images removed");
  Ok(())
}

use crate::{
  PnpError,
  database::{DatabaseEntryDb, ImageEntry},
};

pub fn clean_temp_images() -> Result<(), PnpError> {
  let mut count = 0;
  for id in ImageEntry::db_list_ids()? {
    if ImageEntry::db_get(&id)?.temp {
      ImageEntry::db_remove(&id)?;
      count += 1;
    }
  }

  log::info!("{count} temp images removed");
  Ok(())
}

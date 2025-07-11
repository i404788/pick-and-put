import fs from 'node:fs/promises';
import 'server-only';

const DB_FILE = 'components.db'

export async function getDatabaseData(): Promise<Uint8Array> {
  try {
    return await fs.readFile(DB_FILE)
  } catch (error) {
    console.error('Error reading database file:', error)
    return new Uint8Array()
  }
}

// export async function setetDatabaseData(data: Uint8Array) {
//   'use server';

//   try {
//     // fs.writeFileSync(DB_FILE, data)
//   } catch (error) {
//     console.error('Error writing database file:', error)
//   }
// }

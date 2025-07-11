"use server";

import fs from 'node:fs/promises';
import 'server-only';

const DB_FILE = 'data.db'

export async function getDatabaseData(): Promise<Uint8Array | null> {
  try {
    return await fs.readFile(DB_FILE)
  } catch (error) {
    console.error('Error reading database file:', error)
    return null
  }
}

export async function setDatabaseData(data: Uint8Array) {
  console.log('Writing database file:', DB_FILE)

  try {
    console.log('Writing database file:', DB_FILE)
    await fs.writeFile(DB_FILE, data)
  } catch (error) {
    console.error('Error writing database file:', error)
  }
}

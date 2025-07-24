/** biome-ignore-all lint/correctness/useExhaustiveDependencies: We handle this manually now! */

import { Database } from '@/pnp-lib/pick_and_put_lib';
import { useEffect, useRef, useState, } from 'react';
import { getDatabaseData, setDatabaseData } from './database.server';


export interface DatabaseContext extends Omit<Database, 'free' | 'setData' | 'getData' | 'onChange'> {
  loading: boolean;
  changed: number;
}

export function useDatabase(): DatabaseContext {
  const db = useRef(new Database());
  const [loading, $loading] = useState(true);
  const [changed, $changed] = useState(0);


  async function initialize() {
    const data = await getDatabaseData()
    if (data) db.current.setData(data);
  }

  async function save() {
    try {
      console.log("Saving database data");
      const data = db.current.getData();
      await setDatabaseData(data);
    } catch (error) {
      console.error("Error saving database data:", error);
    } finally {
      // Resubscribe to changes because Rust always deletes the old listeners?
    }
  }

  useEffect(() => {
    // Always replace the listeners
    db.current.onChange(async () => $changed(changed + 1));

    // Do not save on the first change / onmounted
    if (changed === 0) return;
    // Store.notify();

    // Debounce the save operation so we don't save too frequently
    const id = setTimeout(() => save(), 300);
    return () => clearTimeout(id);
  }, [changed]);

  useEffect(() => {
    initialize().finally(() => $loading(false))
  }, []);


  return <any>Object
    .getOwnPropertyNames(Database.prototype)
    .filter(key => !['free' , 'setData' , 'getData' , 'onChange'].includes(key))
    .reduce(
      (obj, fnKey) => Object.assign(obj, { [fnKey]: db.current[fnKey]!.bind(db.current) }),
      { loading, changed }
    )
}



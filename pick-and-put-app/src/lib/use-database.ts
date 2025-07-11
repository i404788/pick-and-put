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

  return {
    loading,
    changed,
    
    compPut: db.current.compPut.bind(db.current),
    compGet: db.current.compGet.bind(db.current),
    compGetAll: db.current.compGetAll.bind(db.current),
    compExists: db.current.compExists.bind(db.current),
    compRemove: db.current.compRemove.bind(db.current),

    paramPut: db.current.paramPut.bind(db.current),
    paramGet: db.current.paramGet.bind(db.current),
    paramGetAll: db.current.paramGetAll.bind(db.current),
    paramExists: db.current.paramExists.bind(db.current),
    paramRemove: db.current.paramRemove.bind(db.current),
    paramCreate: db.current.paramCreate.bind(db.current),
    
    compSetParamId: db.current.compSetParamId.bind(db.current),
  }
}



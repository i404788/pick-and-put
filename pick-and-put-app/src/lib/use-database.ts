/** biome-ignore-all lint/correctness/useExhaustiveDependencies: We handle this manually now! */

import { Database } from '@/pnp-lib/pick_and_put_lib';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { getDatabaseData, setDatabaseData } from './database.server';


export interface DatabaseContext extends Omit<Database, 'free' | 'set_data' | 'get_data' | 'on_change'> {
  loading: boolean;
  changed: number;
}

export function useDatabase(): DatabaseContext {
  const db = useRef(new Database());
  const [loading, $loading] = useState(true);
  const [changed, $changed] = useState(0);


  async function initialize() {
    const data = await getDatabaseData()
    if (data) db.current.set_data(data);
  }

  async function save() {
    try {
      console.log("Saving database data");
      const data = db.current.get_data();
      await setDatabaseData(data);
    } catch (error) {
      console.error("Error saving database data:", error);
    } finally {
      // Resubscribe to changes because Rust always deletes the old listeners?
    }
  }

  useEffect(() => {
    // Always replace the listeners
    db.current.on_change(async () => $changed(changed + 1));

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
    
    get_component: db.current.get_component.bind(db.current),
    get_components: db.current.get_components.bind(db.current),
    put_component: db.current.put_component.bind(db.current),
    remove_component: db.current.remove_component.bind(db.current),
    exists_component: db.current.exists_component.bind(db.current),

    put_param: db.current.put_param.bind(db.current),
    get_param: db.current.get_param.bind(db.current),
  }
}



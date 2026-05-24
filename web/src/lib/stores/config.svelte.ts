import type { Config } from "$lib/api/config";
import { defaultConfigClient, type ConfigClient } from "$lib/api/config";

function defaultConfig(): Config {
  return { enable_destructive_delete: false };
}

export function createConfigStore(client: ConfigClient = defaultConfigClient) {
  let state = $state<Config>(defaultConfig());
  let loaded = $state(false);
  let error = $state<string | undefined>(undefined);

  async function refresh() {
    try {
      state = await client.get();
      error = undefined;
      loaded = true;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    }
  }

  return {
    get value() {
      return state;
    },
    get loaded() {
      return loaded;
    },
    get error() {
      return error;
    },
    refresh,
    async setEnableDestructiveDelete(value: boolean) {
      state = await client.set({ enable_destructive_delete: value });
    },
  };
}

export type ConfigStore = ReturnType<typeof createConfigStore>;

// Module-level singleton so app code shares one store instance.
export const configStore = createConfigStore();

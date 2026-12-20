import { computed, ref } from "vue";
import { router } from "@inertiajs/vue3";

const TOKEN_KEY = "kasway_bearer_token";
const STORE_KEY = "kasway_active_store_id";

const token = ref<string>("");
const activeStoreId = ref<string>("");
const stores = ref<Array<Record<string, any>>>([]);
const currentUser = ref<Record<string, any> | null>(null);
const bootstrapped = ref(false);
const loadingContext = ref(false);

function readStorage(key: string): string {
  if (typeof window === "undefined") return "";
  try {
    return window.localStorage.getItem(key) ?? "";
  } catch {
    return "";
  }
}

function writeStorage(key: string, value: string) {
  if (typeof window === "undefined") return;
  try {
    if (value) window.localStorage.setItem(key, value);
    else window.localStorage.removeItem(key);
  } catch {
    // Ignore storage quota / privacy mode errors.
  }
}

export class ApiClientError extends Error {
  status: number;
  code?: string;
  constructor(status: number, message: string, code?: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

function extractList(payload: any): Array<Record<string, any>> {
  if (Array.isArray(payload)) return payload;
  if (Array.isArray(payload?.data)) return payload.data;
  return [];
}

function hydrate() {
  if (bootstrapped.value || typeof window === "undefined") return;
  token.value = readStorage(TOKEN_KEY);
  activeStoreId.value = readStorage(STORE_KEY);
  bootstrapped.value = true;
}

export function useKaswayApi() {
  hydrate();

  const isAuthenticated = computed(() => token.value.length > 0);
  const activeStore = computed(
    () =>
      stores.value.find((s) => String(s.public_id ?? s.id) === activeStoreId.value) ??
      stores.value[0] ??
      null,
  );

  function setToken(nextToken: string) {
    token.value = nextToken;
    writeStorage(TOKEN_KEY, nextToken);
  }

  function setActiveStoreId(id: string) {
    activeStoreId.value = id;
    writeStorage(STORE_KEY, id);
  }

  async function apiFetch<T = any>(
    path: string,
    options: { method?: string; body?: unknown; query?: Record<string, string | number | undefined> } = {},
  ): Promise<T> {
    hydrate();
    const url = new URL(`/api${path.startsWith("/") ? path : `/${path}`}`, window.location.origin);
    if (options.query) {
      for (const [k, v] of Object.entries(options.query)) {
        if (v !== undefined && v !== "") url.searchParams.set(k, String(v));
      }
    }

    const headers: Record<string, string> = { Accept: "application/json" };
    if (token.value) headers.Authorization = `Bearer ${token.value}`;
    let body: string | undefined;
    if (options.body !== undefined) {
      headers["Content-Type"] = "application/json";
      body = JSON.stringify(options.body);
    }

    const res = await fetch(url.toString(), {
      method: options.method ?? "GET",
      headers,
      body,
    });

    const text = await res.text();
    if (res.status === 401 && path !== "/login" && path !== "/register") {
      setToken("");
      currentUser.value = null;
      if (typeof window !== "undefined") {
        router.visit("/sign-in");
      }
    }

    if (!res.ok) {
      let message = `Request failed (${res.status})`;
      let code: string | undefined;
      try {
        const parsed = JSON.parse(text);
        if (parsed?.message) message = parsed.message;
        if (parsed?.code) code = parsed.code;
        if (parsed?.errors && typeof parsed.errors === "object") {
          const first = Object.values(parsed.errors).flat()[0];
          if (typeof first === "string") message = first;
        }
      } catch {
        if (text.trim()) message = text.trim().slice(0, 180);
      }
      throw new ApiClientError(res.status, message, code);
    }

    if (res.status === 204 || !text.trim()) return undefined as T;
    return JSON.parse(text) as T;
  }

  async function loadContext(force = false) {
    hydrate();
    if (!token.value) return false;
    if (loadingContext.value && !force) return true;
    loadingContext.value = true;
    try {
      const [userRes, storesRes] = await Promise.all([
        apiFetch<any>("/user"),
        apiFetch<any>("/stores"),
      ]);
      currentUser.value = userRes?.user ?? userRes ?? null;
      const list = extractList(storesRes);
      stores.value = list;
      if (list.length > 0 && !list.some((s) => String(s.public_id ?? s.id) === activeStoreId.value)) {
        const defaultId = String(currentUser.value?.default_store_id ?? list[0].public_id ?? list[0].id);
        setActiveStoreId(defaultId);
      }
      return true;
    } catch {
      return false;
    } finally {
      loadingContext.value = false;
    }
  }

  async function logout() {
    try {
      if (token.value) await apiFetch("/logout", { method: "POST" });
    } catch {
      // Clear local session regardless of server response.
    }
    setToken("");
    setActiveStoreId("");
    stores.value = [];
    currentUser.value = null;
    router.visit("/sign-in");
  }

  return {
    token,
    activeStoreId,
    activeStore,
    stores,
    currentUser,
    isAuthenticated,
    loadingContext,
    setToken,
    setActiveStoreId,
    apiFetch,
    loadContext,
    logout,
    extractList,
  };
}

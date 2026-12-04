// A member created for one test, so a test that signs out or changes the
// password never touches the shared seeded accounts.
import type { BrowserContext } from "@playwright/test";
import { newApi, postJson } from "./api-client";
import { loginApi, storageStatePath } from "./auth";

export async function signInFresh(
  context: BrowserContext,
  email: string,
  password: string,
): Promise<void> {
  const api = await loginApi(email, password);
  await context.addCookies((await api.storageState()).cookies);
  await api.dispose();
}

export async function createFreshUser(
  tag: string,
): Promise<{ email: string; password: string; id: number }> {
  const email = `t25-${tag}-${Date.now()}@example.test`;
  const temporary = "t25-e2e-temp-1";
  const password = "t25-e2e-pass-1";
  const admin = await newApi(storageStatePath("admin"));
  const { id } = await postJson<{ id: number }>(admin, "/api/identity/users", {
    email,
    password: temporary,
  });
  await admin.dispose();
  const first = await loginApi(email, temporary);
  await postJson(first, "/api/identity/me/password", { password });
  await first.dispose();
  return { email, password, id };
}

export async function deleteUser(id: number): Promise<void> {
  const admin = await newApi(storageStatePath("admin"));
  await admin.delete(`/api/identity/users/${id}`);
  await admin.dispose();
}

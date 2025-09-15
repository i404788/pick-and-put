import { API_URL } from "./api";
import { ulid } from "ulid";

const BASE_URL = `http://${API_URL}`;

export async function uploadFile(name: string, data: Uint8Array): Promise<string> {
  const ext = name.split(".").pop() ?? "";
  const id = ulid();
  const path = `${id}.${ext}`;

  const resp = await fetch(`${BASE_URL}/upload/${path}`, {
    method: "POST",
    body: data,
    headers: {
      "Content-Type": `application/octet-stream`,
      "Content-Disposition": `attachment; filename="${name}"`,
    },
  });

  if (!resp.ok) {
    throw new Error(`Failed to upload file: ${resp.status} ${resp.statusText}`);
  }

  return path;
}

export function getFileSrc(path: string): string {
  return `${BASE_URL}/files/${path}`;
}

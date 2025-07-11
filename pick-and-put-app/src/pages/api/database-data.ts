import { getDatabaseData } from "@/lib/database-data";
import { NextApiRequest, NextApiResponse } from 'next';

export default async function handler(
  req: NextApiRequest,
  res: NextApiResponse<any>
) {
  const f = await getDatabaseData()
  console.log(f);
  
  res.status(200).json({ message: 'Hello from Next.js!' })
}
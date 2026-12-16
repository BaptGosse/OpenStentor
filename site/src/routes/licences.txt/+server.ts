import { licences } from '#lib/server/licences.ts';

export const prerender = true;

export const GET = () => new Response(licences(), { headers: { 'content-type': 'text/plain; charset=utf-8' } });

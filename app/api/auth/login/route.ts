import { NextResponse } from 'next/server';
import { getSession } from '@/lib/auth';

export async function POST(request: Request) {
  try {
    const body = await request.json();

    // Forward to Rust backend
    const res = await fetch('http://host.docker.internal:8080/api/auth/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });

    const data = await res.json();

    if (!res.ok) {
      return NextResponse.json(data, { status: res.status });
    }

    // Set session cookie
    const session = await getSession();
    session.isLoggedIn = true;
    session.userId = data.id;
    session.email = data.email;
    session.role = data.role;
    session.name = data.name;
    await session.save();

    return NextResponse.json(data);
  } catch (error) {
    console.error('Login error:', error);
    return NextResponse.json({ error: 'Login failed' }, { status: 500 });
  }
}

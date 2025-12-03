import { NextResponse } from 'next/server';

export async function POST(request: Request) {
  try {
    const body = await request.json();
    
    console.log('[REGISTER PROXY] Forwarding to backend:', body);
    
    // Forward to Rust backend
    const res = await fetch('http://localhost:8080/api/auth/register', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });

    console.log('[REGISTER PROXY] Backend response status:', res.status);
    
    // Try to parse JSON response
    let data;
    const text = await res.text();
    console.log('[REGISTER PROXY] Backend response:', text);
    
    try {
      data = JSON.parse(text);
    } catch (e) {
      console.error('[REGISTER PROXY] Failed to parse JSON:', text);
      return NextResponse.json({ error: 'Invalid response from backend' }, { status: 500 });
    }

    if (!res.ok) {
      return NextResponse.json(data, { status: res.status });
    }

    return NextResponse.json(data);
  } catch (error) {
    console.error('[REGISTER PROXY] Registration error:', error);
    return NextResponse.json({ error: 'Registration failed' }, { status: 500 });
  }
}

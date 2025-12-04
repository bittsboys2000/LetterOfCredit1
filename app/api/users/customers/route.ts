import { NextResponse } from 'next/server';
import { getSession } from '@/lib/auth';

export async function GET() {
  try {
    const session = await getSession();
    if (!session.isLoggedIn || session.role !== 'BANK') {
      return NextResponse.json({ error: 'Unauthorized' }, { status: 401 });
    }

    // Forward to Rust backend
    const res = await fetch('http://host.docker.internal:8080/api/users/customers');

    if (!res.ok) {
      throw new Error('Failed to fetch customers from backend');
    }

    const customers = await res.json();
    return NextResponse.json(customers);
  } catch (error) {
    console.error('Error fetching customers:', error);
    return NextResponse.json({ error: 'Failed to fetch customers' }, { status: 500 });
  }
}

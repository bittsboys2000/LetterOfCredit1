import { NextResponse } from 'next/server';
import type { NextRequest } from 'next/server';
import { getIronSession } from 'iron-session';
import { jwtVerify } from 'jose';

export async function middleware(req: NextRequest) {
  console.log(`[Middleware] Request: ${req.nextUrl.pathname}`);
  const res = NextResponse.next();
  
  // Only run on /api routes
  if (req.nextUrl.pathname.startsWith('/api')) {
    // Skip auth injection for download endpoints (they work without user context for viewing)
    if (req.nextUrl.pathname.includes('/download')) {
      console.log('[Middleware] Allowing download request without auth headers');
      return res;
    }

    // Check for rust_token (JWT) from Rust backend
    const rustToken = req.cookies.get('rust_token')?.value;

    if (rustToken) {
      try {
        const secret = new TextEncoder().encode(
          process.env.SESSION_SECRET || 'secret'
        );
        const { payload } = await jwtVerify(rustToken, secret);
        
        if (payload.sub) {
          res.headers.set('x-user-id', payload.sub as string);
          // @ts-ignore
          res.headers.set('x-user-role', payload.role as string);
          return res;
        }
      } catch (e) {
        console.error('JWT verification failed:', e);
      }
    }

    // Fallback to iron-session (for legacy/transition)
    const session = await getIronSession(req, res, {
      password: process.env.SECRET_COOKIE_PASSWORD || 'complex_password_at_least_32_characters_long',
      cookieName: 'secure-docs-session',
      cookieOptions: {
        secure: process.env.NODE_ENV === 'production',
      },
    });

    // @ts-ignore
    if (session.userId) {
      // @ts-ignore
      res.headers.set('x-user-id', session.userId);
      // @ts-ignore
      res.headers.set('x-user-role', session.role);
    }
  }

  return res;
}

export const config = {
  matcher: '/api/:path*',
};

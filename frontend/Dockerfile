# Build stage
FROM node:22-alpine AS builder

# Install pnpm
RUN corepack enable && corepack prepare pnpm@10 --activate

WORKDIR /app

# Accept build arguments
ARG NEXT_PUBLIC_CANARY_MODE
ARG NEXT_PUBLIC_API_URL
ARG NEXT_PUBLIC_BUILD_COMMIT

# Set environment variables for build
ENV NEXT_PUBLIC_CANARY_MODE=$NEXT_PUBLIC_CANARY_MODE
ENV NEXT_PUBLIC_API_URL=$NEXT_PUBLIC_API_URL
ENV NEXT_PUBLIC_BUILD_COMMIT=$NEXT_PUBLIC_BUILD_COMMIT

# Copy package files and pnpm build-script approvals
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./

# Install dependencies
RUN pnpm install --frozen-lockfile

# Copy source code
COPY . .

# Build the application with webpack (needed for standalone output and custom webpack config)
RUN npx next build --webpack

# Runtime stage
FROM node:22-alpine

WORKDIR /app

ENV NODE_ENV=production

# The base image ships busybox 1.38.0-r9, which has CVE-2026-124747. Pinned like the backend's
# packages, so the build fails once Alpine replaces this revision. Bump the pin when it does.
RUN apk add --no-cache busybox=1.38.0-r13 busybox-binsh=1.38.0-r13 ssl_client=1.38.0-r13

# Create non-root user
RUN addgroup --system --gid 1001 nodejs && \
    adduser --system --uid 1001 nextjs

# The base image's package managers never run here and bring their own vulnerable dependencies.
RUN rm -rf /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/corepack /opt/yarn-v* \
    /usr/local/bin/npm /usr/local/bin/npx /usr/local/bin/corepack /usr/local/bin/yarn /usr/local/bin/yarnpkg

# Copy public assets owned by the runtime user: the deploy checkout uses a
# restrictive umask, so files can arrive as 0600 and be unreadable otherwise.
COPY --from=builder --chown=nextjs:nodejs /app/public ./public

# Copy standalone build (includes bundled node_modules)
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./

# Copy static files
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static

USER nextjs

EXPOSE 3000

ENV PORT=3000
ENV HOSTNAME="0.0.0.0"

# Run with node directly (not npm start)
CMD ["node", "server.js"]

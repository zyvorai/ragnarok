# Build stage
FROM docker.io/library/node:26-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM docker.io/library/nginx:1.30-alpine

# Create non-root user and set up directories
RUN addgroup -g 1001 -S appuser && \
    adduser -u 1001 -S appuser -G appuser && \
    chown -R appuser:appuser /var/cache/nginx /var/log/nginx /var/run /etc/nginx/conf.d && \
    rm -f /etc/nginx/conf.d/default.conf

# Backend host: "backend" for docker-compose, "ragnarok-backend" for k8s
ENV BACKEND_HOST=backend
ENV BACKEND_PORT=5010

# Copy nginx config as template (nginx image auto-runs envsubst on /etc/nginx/templates/*.template)
COPY nginx.conf /etc/nginx/templates/default.conf.template

# Copy built assets from builder
COPY --from=builder /app/dist /usr/share/nginx/html

USER appuser

EXPOSE 5010

CMD ["nginx", "-g", "daemon off;"]

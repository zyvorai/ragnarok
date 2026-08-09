FROM docker.io/library/golang:1.23-alpine AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 go build -ldflags="-s -w" -o /ragnarok-operator .

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=build /ragnarok-operator /ragnarok-operator
USER nonroot:nonroot
ENTRYPOINT ["/ragnarok-operator"]

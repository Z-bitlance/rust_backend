FROM rust:1.75-alpine AS builder

# 安装构建依赖
RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /app

# 复制Cargo文件
COPY Cargo.toml Cargo.lock ./

# 创建虚拟main.rs来构建依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs

# 构建依赖
RUN cargo build --release

# 删除虚拟main.rs
RUN rm src/main.rs

# 复制源代码
COPY src ./src

# 构建应用
RUN cargo build --release

# 运行时镜像
FROM alpine:latest

# 安装运行时依赖
RUN apk add --no-cache ca-certificates

WORKDIR /app

# 复制二进制文件
COPY --from=builder /app/target/release/rust_backend /app/rust_backend

# 暴露端口
EXPOSE 3030

# 运行应用
CMD ["./rust_backend"]

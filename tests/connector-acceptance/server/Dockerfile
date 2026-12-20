# The proxy as the connector's test fixture runs a server: one container that answers on
# 8024 (HTTP) and 8124 (gRPC), with its own PostgreSQL inside. The binary is built beforehand
# (build.sh), so that a change to the proxy rebuilds only this thin image.
FROM postgres:18.7-bookworm
COPY axon-postgres-proxy /usr/local/bin/axon-postgres-proxy
COPY entrypoint.sh /usr/local/bin/proxy-entrypoint.sh
EXPOSE 8024 8124
ENTRYPOINT ["/usr/local/bin/proxy-entrypoint.sh"]

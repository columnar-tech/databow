---
icon: lucide/database
---

<!--
Copyright 2026 Columnar Technologies Inc.
SPDX-License-Identifier: Apache-2.0
-->

# Databases

databow can connect to any database with a compatible ADBC driver.

## Amazon Athena

Install the Amazon Athena driver with dbc:

```sh
dbc install athena
```

Connect to Amazon Athena:

```sh
databow --uri athena://us-east-1/my-workgroup
```

## Amazon Redshift

Install the Amazon Redshift driver with dbc:

```sh
dbc install redshift
```

Connect to Amazon Redshift:

```sh
databow --driver redshift --uri postgresql://localhost:5439 --option redshift.cluster_type=redshift-serverless --option redshift.workgroup_name=<WORKGROUP_NAME> --option redshift.db_name=sample_data_dev
```

## Apache Cassandra

Install the Apache Cassandra driver with dbc:

```sh
dbc install --pre cassandra
```

Connect to Apache Cassandra:

```sh
databow --driver cassandra --uri cassandra://localhost:9042/my_keyspace
```

## Apache DataFusion

Install the Apache DataFusion driver with dbc:

```sh
dbc install datafusion
```

Connect to Apache DataFusion:

```sh
databow --driver datafusion
```

## Apache Doris

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to Apache Doris:

```sh
databow --driver flightsql --uri grpc://localhost:8070 --username root
```

## Apache Druid

Install the Apache Druid driver with dbc:

```sh
dbc install --pre druid
```

Connect to Apache Druid:

```sh
databow --driver druid --uri "druid://localhost:8888?tls=false"
```

## Apache Spark

Install the Apache Spark driver with dbc:

```sh
dbc install --pre spark
```

Connect to Apache Spark:

```sh
databow --driver spark --uri "spark://admin@localhost:15002?auth_type=none&api=connect"
```

## BigQuery

Install the BigQuery driver with dbc:

```sh
dbc install bigquery
```

Connect to BigQuery:

```sh
databow --driver bigquery --option adbc.bigquery.sql.project_id=my-gcp-project --option adbc.bigquery.sql.dataset_id=bigquery-public-data
```

## CedarDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to CedarDB:

```sh
databow --uri postgresql://postgres:test@localhost:5432/postgres
```

## chDB

Install the chDB driver with dbc:

```sh
dbc install chdb
```

Connect to chDB (in-memory):

```sh
databow --driver chdb
```

Connect to chDB (persistent):

```sh
databow --driver chdb --uri data.chdb
```

## Citus

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to Citus:

```sh
databow --uri postgresql://postgres:password@localhost:5432/postgres
```

## ClickHouse

Install the ClickHouse driver with dbc:

```sh
dbc install clickhouse
```

Connect to ClickHouse:

```sh
databow --driver clickhouse --uri http://localhost:8123 --username user --password pass
```

## CockroachDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to CockroachDB:

```sh
databow --uri postgresql://username:password@localhost:26257/db --statement-option adbc.postgresql.use_copy=false
```

## CrateDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to CrateDB:

```sh
databow --uri postgresql://crate@localhost:5432/crate --statement-option adbc.postgresql.use_copy=false
```

## Databricks

Install the Databricks driver with dbc:

```sh
dbc install databricks
```

Connect to Databricks:

```sh
databow --driver databricks --uri databricks://token:<personal-access-token>@<server-hostname>:<port-number>/<http-path>
```

## Dremio

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to Dremio:

```sh
databow --driver flightsql --uri grpc+tcp://localhost:32010 --username admin --password password1
```

## DuckDB

Install the DuckDB driver with dbc:

```sh
dbc install duckdb
```

Connect to DuckDB (in-memory):

```sh
databow --driver duckdb
```

Connect to DuckDB (persistent):

```sh
databow --driver duckdb --option path=data.db
```

## DuckDB Quack server

Install the Quack driver with dbc:

```sh
dbc install quack
```

Connect to a DuckDB Quack server:

```sh
databow --driver quack --uri 'quack://localhost:9494/?token=<AUTH_TOKEN>'
```

## Exasol

Install the Exasol driver with dbc:

```sh
dbc install exasol
```

Connect to Exasol:

```sh
databow --driver exasol --uri 'exasol://sys:exasol@localhost:9563/?tls=true&validateservercertificate=0'
```

## Firebolt

Install the Firebolt driver with dbc:

```sh
dbc install firebolt
```

Connect to Firebolt:

```sh
databow --driver firebolt --uri 'firebolt://localhost:3473?ssl_mode=disable'
```

## GreptimeDB

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to GreptimeDB:

```sh
databow --driver mysql --uri 'root:@tcp(localhost:4002)/public'
```

## IBM Db2

Install the IBM Db2 driver with dbc:

```sh
dbc install --pre db2
```

Connect to IBM Db2:

```sh
databow --driver db2 --uri 'DATABASE=testdb;UID=db2inst1;PWD=password;HOSTNAME=127.0.0.1;PORT=50000;PROTOCOL=TCPIP'
```

## InfluxDB

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to InfluxDB:

```sh
databow --driver flightsql --uri grpc+tcp://localhost:8181 --option 'adbc.flight.sql.authorization_header=Bearer <AUTH_TOKEN>' --option adbc.flight.sql.rpc.call_header.database=_internal
```

## MariaDB

Install the MariaDB driver with dbc:

```sh
dbc install mariadb
```

Connect to MariaDB:

```sh
databow --uri mariadb://root:my-secret-pw@localhost:3306/sys
```

## Materialize

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to Materialize:

```sh
databow --uri postgresql://materialize@localhost:6875/materialize --statement-option adbc.postgresql.use_copy=false
```

## Microsoft SQL Server

Install the Microsoft SQL Server driver with dbc:

```sh
dbc install mssql
```

Connect to Microsoft SQL Server:

```sh
databow --driver mssql --uri sqlserver://sa:pwd@localhost:1433?database=demo
```

## MotherDuck

Install the MotherDuck driver with dbc:

```sh
dbc install --pre motherduck
```

Connect to MotherDuck:

```sh
databow --uri motherduck://pg.us-east-1-aws.motherduck.com/sample_data
```

## MySQL

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to MySQL:

```sh
databow --driver mysql --uri 'root:my-secret-pw@tcp(localhost:3306)/sys'
```

## Neon

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to Neon:

```sh
databow --uri postgresql://cloud_admin:cloud_admin@localhost:55433/postgres
```

## OceanBase Database

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to OceanBase Database:

```sh
databow --driver mysql --uri 'root@tcp(localhost:2881)/oceanbase'
```

## Oracle Database

Install the Oracle Database driver with dbc:

```sh
dbc install --pre oracle
```

Connect to Oracle Database:

```sh
databow --uri oracle://system:password@localhost:1521/FREEPDB1
```

## ParadeDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to ParadeDB:

```sh
databow --uri postgresql://postgres:password@localhost:5432/postgres
```

## PostgreSQL

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to PostgreSQL:

```sh
databow --uri postgresql://postgres:password@localhost:5432/postgres
```

## Presto

Install the Presto driver with dbc:

```sh
dbc install --pre presto
```

Connect to Presto:

```sh
databow --driver presto --uri presto://user@localhost:8080/tpch/tiny
```

## QuestDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to QuestDB:

```sh
databow --uri postgresql://admin:quest@localhost:8812/qdb \
    --option adbc.postgresql.type_resolver_mode=builtin \
    --statement-option adbc.postgresql.use_copy=false
```

## Quixote

Install the Quixote driver with dbc:

```sh
dbc install quixote
```

Connect to Quixote:

```sh
databow --driver quixote
```

## RisingWave

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to RisingWave:

```sh
databow --uri postgresql://root@localhost:4566/dev \
    --option adbc.postgresql.type_resolver_mode=builtin \
    --statement-option adbc.postgresql.use_copy=false
```

## Sail

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to Sail:

```sh
databow --driver flightsql --uri grpc://localhost:32010
```

## SingleStore

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to SingleStore:

```sh
databow --driver mysql --uri 'root:YOUR_ROOT_PASSWORD@tcp(localhost:3306)/memsql'
```

## Snowflake

Install the Snowflake driver with dbc:

```sh
dbc install snowflake
```

Connect to Snowflake:

```sh
databow --driver snowflake --uri snowflake://user:pwd@myorg-account1/ANALYTICS_DB/SALES_DATA?warehouse=WH_XL&role=ANALYST
```

## SpurDB

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to SpurDB:

```sh
databow --driver flightsql --uri grpc://localhost:8815
```

## SQLite

Install the SQLite driver with dbc:

```sh
dbc install sqlite
```

Connect to SQLite (in-memory):

```sh
databow --driver sqlite
```

Connect to SQLite (persistent):

```sh
databow --driver sqlite --uri data.db
```

## StarRocks

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to StarRocks:

```sh
databow --driver flightsql --uri grpc://localhost:9408 --username root
```

## Supabase

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to Supabase:

```sh
databow --uri 'postgresql://username:password@aws-0-us-east-2.pooler.supabase.com:5432/postgres?sslmode=require'
```

## Teradata

Install the Teradata driver with dbc:

```sh
dbc install teradata
```

Connect to Teradata:

```sh
databow --driver teradata --uri teradata://YOUR_USERNAME:YOUR_PASSWORD@YOUR_HOST:1025
```

## TiDB

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to TiDB:

```sh
databow --driver mysql --uri 'root@tcp(localhost:4000)/test'
```

## TimescaleDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to TimescaleDB:

```sh
databow --uri postgresql://postgres:password@localhost:5432/postgres
```

## Trino

Install the Trino driver with dbc:

```sh
dbc install trino
```

Connect to Trino:

```sh
databow --driver trino --uri 'https://user@localhost?catalog=tcph&schema=tiny'
```

## Vitess

Install the MySQL driver with dbc:

```sh
dbc install mysql
```

Connect to Vitess:

```sh
databow --driver mysql --uri 'root@tcp(localhost:33577)/test'
```

## XTDB

Install the Arrow Flight SQL driver with dbc:

```sh
dbc install flightsql
```

Connect to XTDB:

```sh
databow --driver flightsql --uri grpc://localhost:3000
```

## Yellowbrick

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to Yellowbrick:

```sh
databow --uri postgresql://ybdadmin:ybdadmin@localhost:5432/yellowbrick
```

## YugabyteDB

Install the PostgreSQL driver with dbc:

```sh
dbc install postgresql
```

Connect to YugabyteDB:

```sh
databow --uri postgresql://yugabyte@localhost:5433/yugabyte
```

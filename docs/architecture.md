# Database architecture

Hertz application / ORM -> hertz-db -> vendor driver -> database protocol. The core owns neutral values and lifecycle contracts. Vendor packages own wire protocols, authentication, capability discovery, parameter binding and vendor type conversion. Parameters stay separate from SQL text. Transactions explicitly commit or roll back. Driver capabilities are reported, not assumed. Pools must bound resources and shutdown.

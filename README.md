## README

Order Book DEX 是一个基于 Solana 区块链构建的高性能订单簿式去中心化交易所。它采用红黑树数据结构来维护买卖盘，支持限价单、市价单多种订单类型，并提供完整的maker/taker交易机制。

### API

```rust
// admin做初始化，设定具体系统参数
pub fn initialize(ctx: Context<Initialize>, params: InitializeParams) -> Result<()>;

// 用户将quote/base token质押到quote/base vault pda上
pub fn deposit(ctx: Context<DepositOrWithdraw>, params: DepositParams) -> Result<()>;

// 用户从quote/base vault pda中取回自己的quote/base token
pub fn withdraw(ctx: Context<DepositOrWithdraw>, params: WithdrawParams) -> Result<()>;

// 用户挂单
// 注：如果订单未产生cross，成为maker的限价单；如果订单产生cross，成为taker的市价单并触发matching
pub fn place_limit_order(ctx: Context<PlaceLimitOrder>, order_data: OrderData) -> Result<()>;

// 用户撤单
// 注：只有挂单者才可以取消自己的order
pub fn cancel_order(ctx: Context<CancelOrder>, params: CancelOrderParams) -> Result<()>;
```

### How to build 

```shell
# 安装 Solana CLI
$ sh -c "$(curl -sSfL https://release.solana.com/v1.18.0/install)"

# 安装 Anchor
$ cargo install --git https://github.com/coral-xyz/anchor avm --locked
$ avm install 0.31.1
$ avm use 0.31.1

# 编译项目
$ cd order_book_dex
$ anchor build

# 磁盘清理
$ anchor clean
```

### How to run the test

本项目选择基于LiteSVM构建高效便捷的solana合约的测试框架，免去启动本地节点的过程。

目前测试用例包含了全部API功能的集成测试。

测试用例位于工程路径的/integration_tests/src/lib.rs文件中：

（用于时间原因，测试用例尚未cover将全部的Error，只检测了关键的Error抛出情况）

```rust
#[tokio::test]
async fn test_minimal_example() {..}

#[tokio::test]
async fn test_initialize() {..}

#[tokio::test]
async fn test_deposit() {..}

#[tokio::test]
async fn test_withdraw() {..}

#[tokio::test]
async fn test_place_limit_order() {..}

#[tokio::test]
async fn test_cancel_order() {..}
```

可以通过脚本单独运行测试用例：

```shell
# 请先编译项目
$ cd integration_tests
$ ./scripts/exact_test.sh 测试用例函数名称
# 例子：
$ ./scripts/exact_test.sh test_place_limit_order
```

成功执行会有如下输出：

```shell
$ ./scripts/exact_test.sh test_place_limit_order
🚀 Run test: test_place_limit_order
Execute: cargo test --package integration_tests --lib -- test_place_limit_order --exact --show-output 
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.64s
     Running unittests src/lib.rs (target/debug/deps/integration_tests-49a6f1e3311a1f52)

running 1 test
test test_place_limit_order ... ok

successes:

---- test_place_limit_order stdout ----
Create an account: 98jsurS8wtKoboizBqh1e4V4qrscBYdoyP6CvgrZp7Rq
Create asks account: 98jsurS8wtKoboizBqh1e4V4qrscBYdoyP6CvgrZp7Rq
Create an account: ANuxnVqK4LuuTrr4RqwYDCfR57L6RdMN8H2gRdfMbzco
Create bids account: ANuxnVqK4LuuTrr4RqwYDCfR57L6RdMN8H2gRdfMbzco
Create an account: 8npJc1cFfSSvcfWEGShfs8JSfgsTZVDBcdp4v2DuBeTb
Create traders account: 8npJc1cFfSSvcfWEGShfs8JSfgsTZVDBcdp4v2DuBeTb
Create a token mint: 65cqtPeM86cT7k9iqsALTyRFp5sh2TJ3RgvZNptLk9AR
Create a token mint: HtERnYxGETBnzHsm96vHgn3q3AAFbEzx3gYD8b5udCWn
Create ata for 2Hyp957Uwb6fGvBUzkQeJFj9LPgrdFvTFfoaAnHMYaZy: 9PX82AfpXxW5kdFyDvRXgE7z5TS9VyJG8dikUUpwiqoU
Create ata for 2Hyp957Uwb6fGvBUzkQeJFj9LPgrdFvTFfoaAnHMYaZy: BNWUj6qVZ5XTZRqHGU5t12gKLZwF7AeiemCfgJLRtTBW
Create ata for H5BREXzVVeeVU1Ed24s4pok8tkCJLuEQbhFqYr2j3X2j: 8WZrxojTcrYbXvSHke79U7EWcf1CDuLbqFcUVYxdgN4W
Create ata for H5BREXzVVeeVU1Ed24s4pok8tkCJLuEQbhFqYr2j3X2j: 2PUfFWKxa8EaehqYdfGrLgjwaDKQps4AjoeVfWBZkZFH
Create ata for DdyPGegPQS5rUEqc3wUhEfb9X7jrqvyW9sLHwJbC9yRN: 5xZRZkSvQzdoTK93sMNAkG9PEVoxAXq7cCRw4FybBPKD
Create ata for DdyPGegPQS5rUEqc3wUhEfb9X7jrqvyW9sLHwJbC9yRN: 48g8D4acSzo68XMWSQi2zMB27f7WLXXRv3hmq7vviWkm
Mint token 9PX82AfpXxW5kdFyDvRXgE7z5TS9VyJG8dikUUpwiqoU to 100000000000
Mint token 8WZrxojTcrYbXvSHke79U7EWcf1CDuLbqFcUVYxdgN4W to 100000000000
Mint token 5xZRZkSvQzdoTK93sMNAkG9PEVoxAXq7cCRw4FybBPKD to 100000000000
Mint token BNWUj6qVZ5XTZRqHGU5t12gKLZwF7AeiemCfgJLRtTBW to 10000000000
Mint token 2PUfFWKxa8EaehqYdfGrLgjwaDKQps4AjoeVfWBZkZFH to 10000000000
Mint token 48g8D4acSzo68XMWSQi2zMB27f7WLXXRv3hmq7vviWkm to 10000000000


successes:
    test_place_limit_order

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.21s
```


# Native application assets

## Genesis mint

Each 15 NC atomic units (0.00015 NC) of launch payment authorizes up to another 100,000 whole units of the new asset at genesis. The creator chooses the initial mint within the purchased allowance. The transaction fee is charged separately and does not count toward the allowance. The payer must be able to cover both amounts.

| Launch payment | Maximum genesis mint |
| ---: | ---: |
| 0.00015 NC | 100,000 |
| 0.00030 NC | 200,000 |
| 0.00045 NC | 300,000 |
| 1.50000 NC | 1,000,000,000 |

The supported tier count is 1 through 10,000. The maximum genesis mint is 1 billion whole units per asset. Asset precision does not change this limit. Specify exact integer validation and the handling of payments that do not match a tier before implementation.

## Supply modes

Dynamic supply is the default. The genesis limit applies only to the first mint. Any subsequent issuance follows the asset's published rules. A fixed-supply asset may be selected at creation and has no subsequent issuance. Application asset issuance does not mint NC or WC.

## Optional paired launch

A creator can request two distinct application assets in one native operation. Each asset has its own initial mint, launch allowance, recipients, and supply mode. Both assets must pass native creation checks before either is created. A creator could launch a fixed-supply access asset alongside a dynamic reward asset. A pair may use independent issuance policies. Any coupling, including redemption or shared issuance constraints, requires its own approved policy.

## Open decisions

Define demand evidence, issuance periods and limits, recipients, asset precision and encoding, creation payment disposition, and registry resource protections, and whether a pair has persistent registry metadata. Define paired launch encoding, authorization, fee treatment, and atomic failure behavior. The execution environment for programmable applications remains open. See [ledger](LEDGER.md) and [open questions](../OPEN_QUESTIONS.md).

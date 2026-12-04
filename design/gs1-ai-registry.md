# GS1 Application Identifiers accepted by GS1-128

The GS1-128 encoder validates every element's value length against this table. An Application Identifier (AI) that is not listed is rejected with an invalid barcode error identifying the unknown application identifier.

Provenance: the accepted set and the length rules were observed on 4 December 2026 by calling the public GS1-128 entry point of `milon/barcode` v13.6.0 with every identifier from `00` to `9999` and reading its public error messages. They are the lengths the PHP package enforces. They were not checked line by line against the GS1 Application Identifier definitions in the GS1 General Specifications, section 3, which are the normative public source for the data titles, the formats and the lengths; a difference between this table and that specification is a defect of the PHP package that the port reproduces on purpose, so that both agree on what can be encoded. No file of the PHP package is copied here.

The set is smaller than the GS1 specification: identifiers that the specification defines, such as the measures `3100` to `3709` and the amounts `3900` to `3939`, are rejected by the PHP package as unknown and therefore by the port.

`fixed` means the value has exactly that many characters. `variable` means the value has at least the first and at most the second number of characters. The length is counted in bytes.

| AI | Kind | Value length | GS1 data title |
| --- | --- | --- | --- |
| `00` | fixed | 18 | Serial Shipping Container Code (SSCC-18) |
| `01` | fixed | 14 | Global Trade Item Number (GTIN) |
| `02` | fixed | 14 | GTIN of Contained Trade Items |
| `10` | variable | 1 to 20 | Batch or Lot Number |
| `11` | fixed | 6 | Production Date |
| `12` | fixed | 6 | Due Date |
| `13` | fixed | 6 | Packaging Date |
| `15` | fixed | 6 | Best Before Date |
| `16` | fixed | 6 | Sell By Date |
| `17` | fixed | 6 | Expiration Date |
| `20` | fixed | 2 | Internal Product Variant |
| `21` | variable | 1 to 20 | Serial Number |
| `22` | variable | 1 to 20 | Consumer Product Variant |
| `235` | variable | 1 to 28 | Third Party Controlled, Serialised Extension of GTIN (TPX) |
| `240` | variable | 1 to 30 | Additional Item Identification |
| `241` | variable | 1 to 30 | Customer Part Number |
| `242` | variable | 1 to 6 | Made-to-Order Variation Number |
| `243` | variable | 1 to 20 | Packaging Comnponent Number |
| `250` | variable | 1 to 30 | Second Serial Number |
| `251` | variable | 1 to 30 | Reference to Source Entity |
| `253` | variable | 14 to 30 | Global Document Type Identifier (GDTI) |
| `254` | variable | 1 to 20 | GLN Extension Component |
| `255` | variable | 14 to 25 | Global Coupon Number (GCN) |
| `30` | variable | 1 to 8 | Variable Count of Items (variable measure trade item) |
| `37` | variable | 1 to 8 | Count of trade items |
| `400` | variable | 1 to 30 | Customer's Purchase Order Number |
| `401` | variable | 1 to 30 | Global Identification Number for Consignment (GINC) |
| `402` | fixed | 17 | Global Shipment Identification Number (GSIN) |
| `403` | variable | 1 to 30 | Routing Code |
| `410` | fixed | 13 | Ship To/Deliver To Global Location Number |
| `411` | fixed | 13 | Bill To/Invoice To Global Location Number |
| `412` | fixed | 13 | Purchased From Global Location Number |
| `413` | fixed | 13 | Ship For/Deliver For/Forward To Global Location Number |
| `414` | fixed | 13 | Identification of a Physical Location - Global Location Number |
| `415` | fixed | 13 | Global Location Number of The Invoicing Party |
| `416` | fixed | 13 | Global Location Number of The Production or Service Location |
| `417` | fixed | 13 | Party GLN |
| `420` | variable | 1 to 20 | Ship To/Deliver To Postal Code Within a Single Postal Authority |
| `421` | variable | 4 to 12 | Ship To/Deliver To Postal Code With ISO Country Code |
| `422` | fixed | 3 | Country of Origin of a Trade Item |
| `423` | variable | 3 to 15 | Country of Initial Processing |
| `424` | fixed | 3 | Country of Processing |
| `425` | fixed | 3 | Country of Disassembly |
| `426` | fixed | 3 | Country Covering Full Process Chain |
| `427` | variable | 1 to 3 | Country Subdivision of Origin |
| `4300` | variable | 1 to 35 | Ship-to / Deliver-to company name |
| `4301` | variable | 1 to 35 | Ship-to / Deliver-to contact |
| `4302` | variable | 1 to 70 | Ship-to / Deliver-to address line 1 |
| `4303` | variable | 1 to 70 | Ship-to / Deliver-to address line 2 |
| `4304` | variable | 1 to 70 | Ship-to / Deliver-to suburb |
| `4305` | variable | 1 to 70 | Ship-to / Deliver-to locality |
| `4306` | variable | 1 to 70 | Ship-to / Deliver-to region |
| `4307` | fixed | 2 | Ship-to / Deliver-to country code |
| `4308` | variable | 1 to 30 | Ship-to / Deliver-to telephone number |
| `4310` | variable | 1 to 35 | Return-to company name |
| `4311` | variable | 1 to 35 | Return-to contact |
| `4312` | variable | 1 to 70 | Return-to address line 1 |
| `4313` | variable | 1 to 70 | Return-to address line 2 |
| `4314` | variable | 1 to 70 | Return-to suburb |
| `4315` | variable | 1 to 70 | Return-to locality |
| `4316` | variable | 1 to 70 | Return-to region |
| `4317` | fixed | 2 | Return-to country code |
| `4318` | variable | 1 to 20 | Return-to postal code |
| `4319` | variable | 1 to 30 | Return-to telephone number |
| `4320` | variable | 1 to 35 | Service code description |
| `4321` | fixed | 1 | Dangerous goods flag |
| `4322` | fixed | 1 | Authority to leave |
| `4323` | fixed | 1 | Signature required flag |
| `4324` | fixed | 10 | Not before delivery date time |
| `4325` | fixed | 10 | Not after delivery date time |
| `4326` | fixed | 6 | Release date |
| `7001` | fixed | 13 | NATO Stock Number (NSN) |
| `7002` | variable | 1 to 30 | UN/ECE Meat Carcasses and Cuts Classification |
| `7003` | fixed | 10 | Expiration Date and Time |
| `7004` | variable | 1 to 4 | Active Potency |
| `7005` | variable | 1 to 12 | Catch Area |
| `7006` | fixed | 6 | First Freeze Date |
| `7007` | variable | 6 to 12 | Harvest Date |
| `7008` | variable | 1 to 3 | Species For Fishery Purposes |
| `7009` | variable | 1 to 10 | Fishing Gear Type |
| `7010` | variable | 1 to 2 | Production Method |
| `7020` | variable | 1 to 20 | Refurbishment Lot ID |
| `7021` | variable | 1 to 20 | Functional Status |
| `7022` | variable | 1 to 20 | Revision Status |
| `7023` | variable | 1 to 30 | Global Individual Asset Identifier (GIAI) of an Assembly |
| `7040` | fixed | 4 | GS1 UIC with Extension 1 and Importer index |
| `710` | variable | 1 to 20 | National Healthcare Reimbursement Number (NHRN) - Germany PZN |
| `711` | variable | 1 to 20 | National Healthcare Reimbursement Number (NHRN) - France CIP |
| `712` | variable | 1 to 20 | National Healthcare Reimbursement Number (NHRN) - Spain CN |
| `713` | variable | 1 to 20 | National Healthcare Reimbursement Number (NHRN) - Brasil DRN |
| `714` | variable | 1 to 20 | National Healthcare Reimbursement Number (NHRN) - Portugal AIM |
| `7240` | variable | 1 to 20 | Protocol ID |
| `8001` | fixed | 14 | Roll Products - Width/Length/Core Diameter/Direction/Splices |
| `8002` | variable | 1 to 20 | Cellular Mobile Telphone Identifier |
| `8003` | variable | 15 to 30 | Global Returnable Asset Identifier (GRAI) |
| `8004` | variable | 1 to 30 | Global Individual Asset Identifier (GIAI) |
| `8005` | fixed | 6 | Price per Unit of Measure |
| `8006` | fixed | 18 | Identification of an Individual Trade Item Piece |
| `8007` | variable | 1 to 34 | International Bank Account Number (IBAN) |
| `8008` | variable | 8 to 12 | Date and Time of Production |
| `8009` | variable | 1 to 50 | Optically Readable Sensor Indicator |
| `8010` | variable | 1 to 30 | Component/Part Identifier (CPID) |
| `8011` | variable | 1 to 12 | Component/Part Identifier Serial Number (CPID Serial) |
| `8012` | variable | 1 to 20 | Software Version |
| `8013` | variable | 1 to 30 | Global Model Number (GMN) |
| `8017` | fixed | 18 | Global Service Relation Number to Identify the Relationship Between an Organisation Offering Services and the Provider of Services |
| `8018` | fixed | 18 | Global Service Relation Number to Identify the Relationship Between an Organisation Offering Services and the Recipient of Services |
| `8019` | variable | 1 to 10 | Service Relation Instance Number (SRIN) |
| `8020` | variable | 1 to 25 | Payment Slip Reference Number |
| `8026` | fixed | 18 | Identification of pieces of a trade item (ITIP) contained in a logistic unit |
| `8110` | variable | 1 to 70 | Coupon Code Identification for Use in North America |
| `8111` | fixed | 4 | Loyalty Points of a Coupon |
| `8112` | variable | 1 to 70 | Paperless Coupon Code Identification for Use in North America (AI 8112) |
| `8200` | variable | 1 to 70 | Extended Packaging URL |
| `90` | variable | 1 to 30 | Information Mutually Agreed Between Trading Partners |
| `91` | variable | 1 to 90 | Internal Company Codes |
| `92` | variable | 1 to 90 | Internal Company Codes |
| `93` | variable | 1 to 90 | Internal Company Codes |
| `94` | variable | 1 to 90 | Internal Company Codes |
| `95` | variable | 1 to 90 | Internal Company Codes |
| `96` | variable | 1 to 90 | Internal Company Codes |
| `97` | variable | 1 to 90 | Internal Company Codes |
| `98` | variable | 1 to 90 | Internal Company Codes |
| `99` | variable | 1 to 90 | Internal Company Codes |

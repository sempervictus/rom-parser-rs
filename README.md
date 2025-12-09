# rom-parser-rs

`rom-parser-rs` is a Rust implementation of a ROM image parser and fixer for PCI ROMs. It identifies valid ROM headers, extracts PCIR (PCI ROM Image) metadata, and optionally modifies vendor/device IDs or corrects invalid checksums.

## Build

```sh
cargo build --release
```

## Usage

### View ROM Contents

```sh
./target/release/rom-parser-rs [ROM image file]
```

### Modify ROM Contents

```sh
./target/release/rom-parser-rs --edit [ROM image file]
```

## Input Requirements

1. Obtain the ROM image via sysfs:
   ```sh
   cd /sys/bus/pci/devices/0000:01:00.0/
   echo 1 > rom
   cat rom > /tmp/image.rom
   echo 0 > rom
   ```

2. Use the resulting file as input to the tool.

## Output

For each valid ROM signature found:
- Prints header offset and PCIR offset
- Displays PCIR type (x86 PC-AT, EFI)
- Shows vendor, device, and class IDs in hexadecimal
- Displays PCIR and ROM revisions
- For EFI ROMs: validates signature and prints subsystem/machine type
- If `--edit` is specified: prompts to modify vendor/device IDs
- Checks ROM checksum and offers to fix if invalid

### Example Output

```
Valid ROM signature found @0h, PCIR offset 170h
	PCIR: type 0 (x86 PC-AT)
	PCIR: vendor: 10de, device: 2717, class: 030000
	PCIR: revision 0, vendor revision: 1
Valid ROM signature found @fe00h, PCIR offset 1ch
	PCIR: type 3 (EFI)
	PCIR: vendor: 0000, device: 0000, class: 000000
	PCIR: revision 3, vendor revision: 0
		EFI: Signature Valid, Subsystem: Boot, Machine: X64
	Last image
```

## Important Notes

- The tool modifies the ROM file in place. Always make a backup before running.
- The tool searches for valid ROM signatures every 512 bytes.
- Only processes the first valid ROM signature found.
- PCIR structure validation includes signature and alignment checks.
- For EFI ROMs, header signature must be `0x0ef1` to be considered valid.
- Checksum correction is performed by subtracting the current sum from byte 6 of the ROM.

## Supported Architectures (EFI)

- IA-32 (0x014c)
- Itanium (0x0200)
- EFI Byte Code (0x0EBC)
- X64 (0x8664)
- ARM (0x01c2)
- ARM 64-bit (0xaa64)


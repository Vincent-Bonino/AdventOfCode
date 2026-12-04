use crate::day04::model::BarcodeColor;

pub(super) fn solve_part_one(barcodes: &[Vec<BarcodeColor>]) -> String {
    barcodes
        .iter()
        .map(|barcode| find_shortest_instructions(barcode))
        .sum::<usize>()
        .to_string()
}

pub(super) fn solve_part_two(barcodes: &[Vec<BarcodeColor>]) -> String {
    let single_barcode: Vec<BarcodeColor> = barcodes.iter().flatten().cloned().collect();
    find_shortest_instructions(&single_barcode).to_string()
}

fn find_shortest_instructions(barcode: &[BarcodeColor]) -> usize {
    let length: usize = barcode.len();
    let mut result: Vec<BarcodeColor> = vec![BarcodeColor::Unknown; length];

    // Attempt to find a solution of each length
    'target_len_loop: for target_length in 1..length {
        // Reset the potential result
        result.fill(BarcodeColor::Unknown);

        // Process through the input and test for incompatibilities
        for (index, instruction) in barcode.iter().enumerate() {
            if instruction == &BarcodeColor::Unknown {
                // No additional information is provided
                continue;
            }

            let index_in_target: usize = index % target_length;
            let color_in_target: BarcodeColor = result[index_in_target];

            if color_in_target == BarcodeColor::Unknown {
                // No constraint yet, place the current instruction
                result[index_in_target] = *instruction;
            } else if color_in_target == *instruction {
                // Matches the current constraint
                continue;
            } else {
                // Incompatible instruction, impossible to produce at this target length
                continue 'target_len_loop;
            }
        }

        // No conflicting constraints were found
        return target_length;
    }

    // Found no shorter solution than typing it all
    length
}

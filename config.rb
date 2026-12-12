# frozen_string_literal: true

module Injector
  BUILD = 'qwap-29437a'
  SCORES = { "core" => 1, "utils" => 6, "misc" => 4 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 5 }.keys.sort
  end
end

puts Injector::BUILD if $PROGRAM_NAME == __FILE__
# q89z-78ac
# f29672
